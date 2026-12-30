//! Pattern: Adapter – the kind `local`: the checkout must be at the asked commit, then the run goes to the local build queue (`fs-build run --wait <dir> check`).

use std::process::Command;

use fs_module_runners_natives::commit::check_answer;
use fs_module_runners_natives::state::State;

/// The state and a short detail of one local check.
pub fn check(fs_build: &str, dir: &str, commit: &str) -> (State, String) {
    let head = Command::new("git")
        .args(["-C", dir, "rev-parse", "HEAD"])
        .output();
    let head = match head {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_owned(),
        _ => return (State::Failed, "the checkout has no readable head".into()),
    };
    if check_answer(commit, &head).is_err() {
        return (
            State::Failed,
            format!("the checkout is at {head}, not at the asked commit"),
        );
    }
    match Command::new(fs_build)
        .args(["run", "--wait", dir, "check"])
        .status()
    {
        Ok(s) if s.success() => (State::Done, format!("at {head}")),
        Ok(s) => (State::Failed, format!("fs-build ended with {s}")),
        Err(e) => (State::Failed, format!("fs-build could not start: {e}")),
    }
}
