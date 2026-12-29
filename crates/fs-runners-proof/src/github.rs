//! Pattern: Adapter – the kind `github-actions`: a workflow on the allow list is dispatched on a branch with `gh`, the run is read by id and must belong to the
//! asked commit; a run that does not end within the limit is `lost`, never left `running`.

use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fs_module_runners_natives::commit::check_answer;
use fs_module_runners_natives::send::{Allowed, check_workflow};
use fs_module_runners_natives::state::{State, at, change};

const ALLOW: &str = include_str!("../allow.txt");

fn allowed() -> Vec<Allowed<'static>> {
    ALLOW
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(workflow, commit)| Allowed {
            workflow,
            commit: commit.trim(),
        })
        .collect()
}

fn gh(args: &[&str]) -> Result<String, String> {
    let out = Command::new("gh")
        .args(args)
        .output()
        .map_err(|e| format!("gh could not start: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The newest dispatched run of the workflow on the branch: `(id, head sha, status, conclusion)`.
fn newest(
    repo: &str,
    workflow: &str,
    git_ref: &str,
) -> Result<(u64, String, String, String), String> {
    let json = gh(&[
        "run",
        "list",
        "-R",
        repo,
        "--workflow",
        workflow,
        "--branch",
        git_ref,
        "--event",
        "workflow_dispatch",
        "--limit",
        "1",
        "--json",
        "databaseId,headSha,status,conclusion",
    ])?;
    let v: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let r = v.get(0).ok_or("no dispatched run found")?;
    let text = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_owned();
    Ok((
        r.get("databaseId")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        text("headSha"),
        text("status"),
        text("conclusion"),
    ))
}

/// Dispatches `workflow` of `repo` on `git_ref` and waits for its end.
pub fn check(
    repo: &str,
    workflow: &str,
    git_ref: &str,
    commit: &str,
    limit: u64,
) -> (State, String) {
    if check_workflow(&allowed(), workflow, commit).is_err() {
        return (
            State::Failed,
            "refused: the workflow is not on the allow list at this commit".into(),
        );
    }
    let before = newest(repo, workflow, git_ref).map_or(0, |r| r.0);
    if let Err(e) = gh(&["workflow", "run", workflow, "-R", repo, "--ref", git_ref]) {
        return (State::Failed, format!("dispatch failed: {e}"));
    }
    let (sent_at, begun) = (now(), Instant::now());
    let mut state = State::Sent;
    loop {
        std::thread::sleep(Duration::from_secs(10));
        let Ok((id, head, status, conclusion)) = newest(repo, workflow, git_ref) else {
            continue;
        };
        if id != 0 && id != before {
            if check_answer(commit, &head).is_err() {
                return (
                    State::Failed,
                    format!("run {id} is for {head}, not for the asked commit"),
                );
            }
            let next = match (status.as_str(), conclusion.as_str()) {
                ("completed", "success") => State::Done,
                ("completed", _) => State::Failed,
                _ => State::Running,
            };
            if let Ok(s) = change(state, next) {
                state = s;
            }
            if state.is_final() {
                return (state, format!("run {id} at {head}: {conclusion}"));
            }
        }
        let judged = at(state, sent_at, limit, sent_at + begun.elapsed().as_secs());
        if judged == State::Lost {
            return (State::Lost, "no end within the limit".into());
        }
    }
}
