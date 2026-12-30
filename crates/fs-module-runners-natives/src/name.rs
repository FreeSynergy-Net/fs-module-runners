//! Pattern: Specification - the name of a dispatch is composed from the runner, the run and the attempt, so a re-send (a retry, the Linux and the
//! Windows run of one proof) never collides with an earlier dispatch.

use crate::Refusal;

/// `<runner>:<run>:<attempt>`; attempts count from 1.
///
/// # Errors
/// [`Refusal::AttemptZero`] for attempt 0.
pub fn dispatch_name(runner: &str, run: &str, attempt: u32) -> Result<String, Refusal> {
    if attempt == 0 {
        return Err(Refusal::AttemptZero);
    }
    Ok(format!("{runner}:{run}:{attempt}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attempt_makes_the_name_unique() {
        let first = dispatch_name("linux", "run-1", 1).unwrap();
        let again = dispatch_name("linux", "run-1", 2).unwrap();
        let other = dispatch_name("windows", "run-1", 1).unwrap();
        assert_eq!(first, "linux:run-1:1");
        assert!(first != again && first != other);
    }

    #[test]
    fn attempt_zero_is_refused() {
        assert_eq!(dispatch_name("l", "r", 0), Err(Refusal::AttemptZero));
    }
}
