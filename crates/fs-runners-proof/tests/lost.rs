//! Pattern: Arrange-Act-Assert (the proof binary with a fake `gh`): a `gh` that keeps failing ends the dispatch in `lost`, never in a wait without end.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const COMMIT: &str = "d97b20940fba8209c18d80dd30e6c49a432e2e4f";

fn fake_gh(dir: &std::path::Path, body: &str) -> String {
    let path = dir.join("gh");
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().into_owned()
}

fn run(gh: &str, workflow: &str) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_fs-runners-proof"))
        .args([
            "--commit",
            COMMIT,
            "--github",
            "FreeSynergy-Net/x",
            "--ref",
            "main",
            "--workflows",
            workflow,
            "--limit",
            "2",
            "--poll",
            "1",
            "--gh",
            gh,
        ])
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn a_gh_that_keeps_failing_ends_in_lost() {
    let dir = tempdir("lost");
    // the dispatch works, the read before it works (no run yet), every later read of the run fails
    let gh = fake_gh(
        &dir,
        "[ \"$1\" = workflow ] && exit 0\nd=$(dirname \"$0\"); if [ -f \"$d/seen\" ]; then exit 1; fi\ntouch \"$d/seen\"; echo '[]'",
    );
    let (ok, out) = run(&gh, "check.yml");
    assert!(!ok);
    assert!(out.contains("Lost"), "{out}");
}

#[test]
fn a_workflow_that_is_not_on_the_allow_list_is_refused_before_gh_is_called() {
    let dir = tempdir("refused");
    let gh = fake_gh(&dir, "touch called\nexit 0");
    let (ok, out) = run(&gh, "other.yml");
    assert!(!ok);
    assert!(out.contains("refused"), "{out}");
    assert!(!dir.join("called").exists(), "gh was called");
}

fn tempdir(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_foreign_run_that_stays_newest_does_not_hide_ours() {
    let dir = tempdir("foreign");
    // the list holds a newer foreign run (id 9, other commit) and ours (id 5, named with the commit); the first read, before the dispatch, sees no run
    let list = format!(
        "[{{\\\"databaseId\\\":9,\\\"headSha\\\":\\\"x\\\",\\\"status\\\":\\\"in_progress\\\",\\\"conclusion\\\":\\\"\\\",\\\"displayTitle\\\":\\\"proof other\\\"}},{{\\\"databaseId\\\":5,\\\"headSha\\\":\\\"{COMMIT}\\\",\\\"status\\\":\\\"completed\\\",\\\"conclusion\\\":\\\"success\\\",\\\"displayTitle\\\":\\\"check {COMMIT}\\\"}}]"
    );
    let gh = fake_gh(
        &dir,
        &format!(
            "[ \"$1\" = workflow ] && exit 0\nd=$(dirname \"$0\"); if [ -f \"$d/seen\" ]; then echo \"{list}\"; else touch \"$d/seen\"; echo '[]'; fi"
        ),
    );
    let (_, out) = run(&gh, "check.yml");
    // ours is found although the foreign run is newest: the answer names run 5, never "no end within the limit"
    assert!(out.contains("run 5"), "{out}");
}

#[test]
fn a_failed_read_before_the_dispatch_fails_closed_and_nothing_is_dispatched() {
    let dir = tempdir("before");
    // every call fails, a dispatch would leave the marker `dispatched`
    let gh = fake_gh(
        &dir,
        "[ \"$1\" = workflow ] && touch \"$(dirname \"$0\")/dispatched\"\nexit 1",
    );
    let (ok, out) = run(&gh, "check.yml");
    assert!(!ok);
    assert!(out.contains("Failed"), "{out}");
    assert!(
        !dir.join("dispatched").exists(),
        "a dispatch was sent without the read before it"
    );
}
