//! Pattern: State - the state of a dispatch and the changes it may make. A dispatch never stays `running` past its time limit: it becomes `lost`.

use crate::Refusal;

/// The state of a dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Handed to the runner, not yet running.
    Sent,
    /// The runner reports it runs.
    Running,
    /// Finished, the result is there.
    Done,
    /// Finished with a failure of the run itself.
    Failed,
    /// The runner did not answer within its time limit.
    Lost,
}

impl State {
    /// A dispatch in one of these states never changes again.
    #[must_use]
    pub fn is_final(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Lost)
    }
}

/// The change from `from` to `to`: forward only (sent, running, then a final state; `sent` may end directly), never out of a final state.
///
/// # Errors
/// [`Refusal::StateChange`] for any other change.
pub fn change(from: State, to: State) -> Result<State, Refusal> {
    let ok = match from {
        State::Sent => matches!(
            to,
            State::Running | State::Done | State::Failed | State::Lost
        ),
        State::Running => matches!(to, State::Done | State::Failed | State::Lost),
        State::Done | State::Failed | State::Lost => false,
    };
    if ok {
        Ok(to)
    } else {
        Err(Refusal::StateChange)
    }
}

/// The state a dispatch has at `now` (seconds): `lost` when it is not final and `sent_at + limit` has passed.
#[must_use]
pub fn at(state: State, sent_at: u64, limit: u64, now: u64) -> State {
    if !state.is_final() && now > sent_at.saturating_add(limit) {
        State::Lost
    } else {
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dispatch_only_moves_forward() {
        assert_eq!(change(State::Sent, State::Running), Ok(State::Running));
        assert_eq!(change(State::Running, State::Done), Ok(State::Done));
        assert_eq!(
            change(State::Running, State::Sent),
            Err(Refusal::StateChange)
        );
        assert_eq!(
            change(State::Done, State::Running),
            Err(Refusal::StateChange)
        );
        assert_eq!(change(State::Lost, State::Done), Err(Refusal::StateChange));
    }

    #[test]
    fn past_the_limit_a_dispatch_is_lost_never_left_running() {
        assert_eq!(at(State::Running, 100, 60, 160), State::Running);
        assert_eq!(at(State::Running, 100, 60, 161), State::Lost);
        assert_eq!(at(State::Sent, 100, 60, 1000), State::Lost);
        assert_eq!(at(State::Done, 100, 60, 1000), State::Done);
        assert_eq!(at(State::Running, u64::MAX, 60, u64::MAX), State::Running);
    }
}
