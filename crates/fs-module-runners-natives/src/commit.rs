//! Pattern: Specification - a commit that a dispatch names is a full commit id: exactly 40 lowercase hexadecimal characters (never a branch, a tag
//! or a short id, which could move or be ambiguous).

use crate::Refusal;

/// The length of a full commit id.
pub const FULL_LENGTH: usize = 40;

/// Accepts a full commit id and nothing else.
///
/// # Errors
/// [`Refusal::CommitNotFull`] for any other text.
pub fn check_full(commit: &str) -> Result<&str, Refusal> {
    let hex = commit
        .bytes()
        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if commit.len() == FULL_LENGTH && hex {
        Ok(commit)
    } else {
        Err(Refusal::CommitNotFull)
    }
}

/// The result of a run is read by its run id AND must belong to the asked commit.
///
/// # Errors
/// [`Refusal::CommitNotFull`] when either side is not a full commit id; [`Refusal::CommitMismatch`] when they differ.
pub fn check_answer(asked: &str, answered: &str) -> Result<(), Refusal> {
    check_full(asked)?;
    check_full(answered)?;
    if asked == answered {
        Ok(())
    } else {
        Err(Refusal::CommitMismatch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn only_a_full_lowercase_commit_passes() {
        assert_eq!(check_full(FULL), Ok(FULL));
        for bad in [
            "",
            "main",
            "v1.0.0",
            "0123456",
            &FULL[..39],
            &format!("{FULL}0"),
            &FULL.to_uppercase(),
        ] {
            assert_eq!(check_full(bad), Err(Refusal::CommitNotFull), "{bad}");
        }
    }

    #[test]
    fn an_answer_for_another_commit_is_refused() {
        let other = "fedcba9876543210fedcba9876543210fedcba98";
        assert_eq!(check_answer(FULL, FULL), Ok(()));
        assert_eq!(check_answer(FULL, other), Err(Refusal::CommitMismatch));
        assert_eq!(check_answer(FULL, "main"), Err(Refusal::CommitNotFull));
    }
}
