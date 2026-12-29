//! Pattern: Specification - what `send` checks before a run leaves: the SAME consent proof the run's own word needs (a runner never widens what the
//! caller may do), a full commit, and for a hosted workflow an entry on the allow list at exactly that commit (never a caller-chosen branch).

use crate::{Refusal, commit};

/// One allowed workflow: its path and the full commit it is pinned to.
#[derive(Debug, Clone, Copy)]
pub struct Allowed<'a> {
    /// The workflow file (for example `.github/workflows/check.yml`).
    pub workflow: &'a str,
    /// The commit it is allowed at.
    pub commit: &'a str,
}

/// The consent check: when the run's own word is human-only, the caller must hold a human consent proof.
///
/// # Errors
/// [`Refusal::ConsentMissing`] when the word needs a human and the caller has none.
pub fn check_consent(
    word_is_human_only: bool,
    caller_has_human_consent: bool,
) -> Result<(), Refusal> {
    if word_is_human_only && !caller_has_human_consent {
        return Err(Refusal::ConsentMissing);
    }
    Ok(())
}

/// The workflow is allowed at exactly the asked commit.
///
/// # Errors
/// [`Refusal::CommitNotFull`] for a commit that is not a full id; [`Refusal::WorkflowNotAllowed`] when no entry matches both.
pub fn check_workflow(
    list: &[Allowed<'_>],
    workflow: &str,
    asked_commit: &str,
) -> Result<(), Refusal> {
    commit::check_full(asked_commit)?;
    if list
        .iter()
        .any(|a| a.workflow == workflow && a.commit == asked_commit)
    {
        Ok(())
    } else {
        Err(Refusal::WorkflowNotAllowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C1: &str = "0123456789abcdef0123456789abcdef01234567";
    const C2: &str = "fedcba9876543210fedcba9876543210fedcba98";
    const LIST: [Allowed<'static>; 1] = [Allowed {
        workflow: ".github/workflows/check.yml",
        commit: C1,
    }];

    #[test]
    fn a_runner_never_widens_what_the_caller_may_do() {
        assert_eq!(check_consent(true, false), Err(Refusal::ConsentMissing));
        assert_eq!(check_consent(true, true), Ok(()));
        assert_eq!(check_consent(false, false), Ok(()));
    }

    #[test]
    fn only_a_listed_workflow_at_its_pinned_commit_is_sent() {
        assert_eq!(
            check_workflow(&LIST, ".github/workflows/check.yml", C1),
            Ok(())
        );
        assert_eq!(
            check_workflow(&LIST, ".github/workflows/check.yml", C2),
            Err(Refusal::WorkflowNotAllowed)
        );
        assert_eq!(
            check_workflow(&LIST, ".github/workflows/release.yml", C1),
            Err(Refusal::WorkflowNotAllowed)
        );
        assert_eq!(
            check_workflow(&LIST, ".github/workflows/check.yml", "main"),
            Err(Refusal::CommitNotFull)
        );
    }
}
