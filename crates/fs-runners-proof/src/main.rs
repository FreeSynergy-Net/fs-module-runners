//! TEMPORARY proof of the runners module (replaced by the workflow run of the workflow module; no own logic beyond the natives).
//!
//! Pattern: Facade – one call sends the check of one repository at one commit to the runner kinds named on the command line and prints the state of every
//! dispatch: `local` hands it to the local build queue (`fs-build`), `github-actions` dispatches the workflow files named in `allow.txt` and reads the run by id.

mod github;
mod local;

use std::process::ExitCode;

use fs_module_runners_natives::commit::check_full;
use fs_module_runners_natives::name::dispatch_name;
use fs_module_runners_natives::state::State;

const USAGE: &str = "usage: fs-runners-proof --commit <40 hex> [--local <checkout> [--fs-build <binary>]] [--github <owner/repo> --ref <branch> --workflows <a.yml,b.yml> [--limit <seconds>] [--gh <program>] [--poll <seconds>] [--allow <workflow commit>]... [--input key=value]... [--pin <commit of the dispatched run>]]";

/// What the command line asked for.
#[derive(Default)]
struct Args {
    commit: String,
    local: Option<String>,
    fs_build: String,
    github: Option<String>,
    git_ref: String,
    workflows: Vec<String>,
    limit: u64,
    gh: String,
    poll: u64,
    allow: Vec<String>,
    inputs: Vec<String>,
    pin: String,
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args {
        fs_build: "fs-build".into(),
        gh: "gh".into(),
        limit: 1800,
        ..Args::default()
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--commit" => a.commit = value,
            "--local" => a.local = Some(value),
            "--fs-build" => a.fs_build = value,
            "--github" => a.github = Some(value),
            "--ref" => a.git_ref = value,
            "--workflows" => a.workflows = value.split(',').map(str::to_owned).collect(),
            "--gh" => a.gh = value,
            "--allow" => a.allow.push(value),
            "--input" => a.inputs.push(value),
            "--pin" => a.pin = value,
            "--poll" => {
                a.poll = value
                    .parse()
                    .map_err(|_| "--poll is a number of seconds".to_owned())?;
            }
            "--limit" => {
                a.limit = value
                    .parse()
                    .map_err(|_| "--limit is a number of seconds".to_owned())?;
            }
            other => return Err(format!("unknown flag {other}")),
        }
    }
    if a.pin.is_empty() {
        a.pin.clone_from(&a.commit);
    }
    check_full(&a.pin)
        .map_err(|_| "--pin must be a full commit id (40 lowercase hex)".to_owned())?;
    check_full(&a.commit)
        .map_err(|_| "--commit must be a full commit id (40 lowercase hex)".to_owned())?;
    Ok(a)
}

/// One printed line per dispatch.
fn report(name: &str, state: State, detail: &str) {
    println!("dispatch {name} {state:?} {detail}");
}

fn run(a: &Args) -> Result<bool, String> {
    let mut all_done = true;
    if let Some(dir) = &a.local {
        let name = dispatch_name("local", "check", 1).map_err(|_| "attempt".to_owned())?;
        let (state, detail) = local::check(&a.fs_build, dir, &a.commit);
        all_done &= state == State::Done;
        report(&name, state, &detail);
    }
    if let Some(repo) = &a.github {
        for workflow in &a.workflows {
            let name = dispatch_name("github-actions", &format!("{repo}/{workflow}"), 1)
                .map_err(|_| "attempt".to_owned())?;
            let (state, detail) = github::check(
                &github::Tool {
                    gh: &a.gh,
                    poll: a.poll,
                    allow: &a.allow,
                    inputs: &a.inputs,
                    pin: &a.pin,
                },
                repo,
                workflow,
                &a.git_ref,
                &a.commit,
                a.limit,
            );
            all_done &= state == State::Done;
            report(&name, state, &detail);
        }
    }
    Ok(all_done)
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)).and_then(|a| run(&a)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn the_program_gh_is_the_default_and_a_flag_replaces_it() {
        let args = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let a = parse(args(&["--commit", sha]).into_iter()).unwrap();
        assert_eq!(a.gh, "gh");
        let a = parse(args(&["--commit", sha, "--gh", "/bin/other"]).into_iter()).unwrap();
        assert_eq!(a.gh, "/bin/other");
    }
}
