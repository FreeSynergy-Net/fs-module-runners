//! Pattern: Filter (the runner choice as a decision over plain values) - a runner is admitted when it is ready and its labels cover every wanted
//! label. Labels are registry keys, compared as whole keys, never as parts of a text.

use crate::Refusal;

/// What the choice reads of one runner.
#[derive(Debug, Clone, Copy)]
pub struct Candidate<'a> {
    /// The key of the runner.
    pub key: &'a str,
    /// Only a ready runner is admitted.
    pub ready: bool,
    /// The labels of the runner (registry keys).
    pub labels: &'a [&'a str],
}

/// True when the runner is ready and covers every wanted label.
#[must_use]
pub fn admits(candidate: &Candidate<'_>, wanted: &[&str]) -> bool {
    candidate.ready && wanted.iter().all(|w| candidate.labels.contains(w))
}

/// The first admitted runner in the given order (the caller orders them; the choice itself has no preference).
///
/// # Errors
/// [`Refusal::NoRunner`] when none is admitted.
pub fn choose<'a>(candidates: &[Candidate<'a>], wanted: &[&str]) -> Result<&'a str, Refusal> {
    candidates
        .iter()
        .find(|c| admits(c, wanted))
        .map(|c| c.key)
        .ok_or(Refusal::NoRunner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runner<'a>(key: &'a str, ready: bool, labels: &'a [&'a str]) -> Candidate<'a> {
        Candidate { key, ready, labels }
    }

    #[test]
    fn the_labels_must_cover_the_wanted_ones() {
        let all = [
            runner("a", true, &["linux"]),
            runner("b", true, &["linux", "windows"]),
        ];
        assert_eq!(choose(&all, &["windows"]), Ok("b"));
        assert_eq!(choose(&all, &["linux"]), Ok("a"));
        assert_eq!(choose(&all, &["linux", "windows"]), Ok("b"));
        assert_eq!(choose(&all, &["arm"]), Err(Refusal::NoRunner));
    }

    #[test]
    fn a_runner_that_is_not_ready_is_never_chosen() {
        let all = [runner("a", false, &["linux"])];
        assert_eq!(choose(&all, &["linux"]), Err(Refusal::NoRunner));
        assert_eq!(choose(&[], &[]), Err(Refusal::NoRunner));
    }

    #[test]
    fn a_label_is_a_whole_key_not_a_part() {
        let all = [runner("a", true, &["linux-arm"])];
        assert_eq!(choose(&all, &["linux"]), Err(Refusal::NoRunner));
    }
}
