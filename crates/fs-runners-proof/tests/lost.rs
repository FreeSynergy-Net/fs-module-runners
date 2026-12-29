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
    // the dispatch itself works, every read of the run fails
    let gh = fake_gh(&dir, "[ \"$1\" = workflow ] && exit 0\nexit 1");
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
