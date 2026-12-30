//! Pattern: Adapter – the kind `github-actions`: a workflow on the allow list is dispatched on a branch with `gh`, the run is read by id and must belong to the
//! asked commit; a run that does not end within the limit is `lost`, never left `running` (the limit is judged first, so a `gh` that keeps failing ends in `lost`).

use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fs_module_runners_natives::commit::check_answer;
use fs_module_runners_natives::send::{Allowed, check_workflow};
use fs_module_runners_natives::state::{State, at, change};

const ALLOW: &str = include_str!("../allow.txt");

/// How `gh` is called and how often the run is read.
pub struct Tool<'a> {
    /// The `gh` program (from the command line, never guessed).
    pub gh: &'a str,
    /// Seconds between two reads.
    pub poll: u64,
    /// More allow-list lines (`<workflow file> <40 hex commit>`) given on the command line (the commit of the reviewed main that runs the proof).
    pub allow: &'a [String],
    /// The inputs of the dispatched workflow (`key=value`).
    pub inputs: &'a [String],
    /// The commit the run itself must be on (the head commit of the dispatched run); the checked commit is a workflow input.
    pub pin: &'a str,
}

fn allowed(extra: &[String]) -> Vec<Allowed<'_>> {
    ALLOW
        .lines()
        .chain(extra.iter().map(String::as_str))
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .map(|(workflow, commit)| Allowed {
            workflow,
            commit: commit.trim(),
        })
        .collect()
}

fn gh(bin: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(bin)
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

/// One run as `gh` lists it.
struct Run {
    id: u64,
    head: String,
    status: String,
    conclusion: String,
    title: String,
}

/// The newest dispatched run of the workflow on the branch.
fn newest(bin: &str, repo: &str, workflow: &str, git_ref: &str) -> Result<Run, String> {
    let json = gh(
        bin,
        &[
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
            "databaseId,headSha,status,conclusion,displayTitle",
        ],
    )?;
    let v: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let r = v.get(0).ok_or("no dispatched run found")?;
    let text = |k: &str| {
        r.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    Ok(Run {
        id: r
            .get("databaseId")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
        head: text("headSha"),
        status: text("status"),
        conclusion: text("conclusion"),
        title: text("displayTitle"),
    })
}

/// Dispatches `workflow` of `repo` on `git_ref` and waits for its end.
pub fn check(
    tool: &Tool<'_>,
    repo: &str,
    workflow: &str,
    git_ref: &str,
    commit: &str,
    limit: u64,
) -> (State, String) {
    let bin = tool.gh;
    if check_workflow(&allowed(tool.allow), workflow, tool.pin).is_err() {
        return (
            State::Failed,
            "refused: the workflow is not on the allow list at this commit".into(),
        );
    }
    let before = newest(bin, repo, workflow, git_ref).map_or(0, |r| r.id);
    let mut dispatch = vec!["workflow", "run", workflow, "-R", repo, "--ref", git_ref];
    for input in tool.inputs {
        dispatch.extend(["-f", input.as_str()]);
    }
    if let Err(e) = gh(bin, &dispatch) {
        return (State::Failed, format!("dispatch failed: {e}"));
    }
    let (sent_at, begun) = (now(), Instant::now());
    let mut state = State::Sent;
    loop {
        if at(state, sent_at, limit, sent_at + begun.elapsed().as_secs()) == State::Lost {
            return (State::Lost, "no end within the limit".into());
        }
        std::thread::sleep(Duration::from_secs(tool.poll));
        let Ok(run) = newest(bin, repo, workflow, git_ref) else {
            continue;
        };
        if run.id == 0 || run.id == before {
            continue;
        }
        // a run of another commit or a run whose name does not name the checked commit is not ours: wait on
        if !run.title.contains(commit) {
            continue;
        }
        if check_answer(tool.pin, &run.head).is_err() {
            return (
                State::Failed,
                format!(
                    "run {} is for {}, not for the asked commit",
                    run.id, run.head
                ),
            );
        }
        let next = match (run.status.as_str(), run.conclusion.as_str()) {
            ("completed", "success") => State::Done,
            ("completed", _) => State::Failed,
            _ => State::Running,
        };
        if let Ok(s) = change(state, next) {
            state = s;
        }
        if state.is_final() {
            return (
                state,
                format!("run {} at {}: {}", run.id, run.head, run.conclusion),
            );
        }
    }
}
