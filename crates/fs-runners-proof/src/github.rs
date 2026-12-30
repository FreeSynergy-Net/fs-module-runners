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

/// The dispatched runs of the workflow on the branch, newest first (the last 20: a run of another commit that stays newest must not hide ours).
fn recent(bin: &str, repo: &str, workflow: &str, git_ref: &str) -> Result<Vec<Run>, String> {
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
            "20",
            "--json",
            "databaseId,headSha,status,conclusion,displayTitle",
        ],
    )?;
    let v: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let list = v.as_array().ok_or("no list of runs")?;
    Ok(list
        .iter()
        .map(|r| {
            let text = |k: &str| {
                r.get(k)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_owned()
            };
            Run {
                id: r
                    .get("databaseId")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0),
                head: text("headSha"),
                status: text("status"),
                conclusion: text("conclusion"),
                title: text("displayTitle"),
            }
        })
        .collect())
}

/// The newest run that is newer than `before` and whose name names the checked commit (a run of another commit is not ours).
fn ours(runs: Vec<Run>, before: u64, commit: &str) -> Option<Run> {
    runs.into_iter()
        .find(|r| r.id != 0 && r.id > before && r.title.contains(commit))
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
    // fail closed: without the read before the dispatch an older run of the same commit could count as ours
    let before = match recent(bin, repo, workflow, git_ref) {
        Ok(runs) => runs.iter().map(|r| r.id).max().unwrap_or(0),
        Err(e) => {
            return (
                State::Failed,
                format!("no read of the runs before the dispatch: {e}"),
            );
        }
    };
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
        let Ok(runs) = recent(bin, repo, workflow, git_ref) else {
            continue;
        };
        let Some(run) = ours(runs, before, commit) else {
            continue;
        };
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
