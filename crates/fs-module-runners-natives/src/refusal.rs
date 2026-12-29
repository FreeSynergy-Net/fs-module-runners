//! Pattern: Value Object - why a rule said no. The composition root turns it into the refusal text of the host (a text key, never a sentence here).

/// A refusal of a native rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The commit is not exactly 40 lowercase hexadecimal characters.
    CommitNotFull,
    /// The attempt number is 0 (attempts count from 1).
    AttemptZero,
    /// No ready runner covers the wanted labels.
    NoRunner,
    /// The caller lacks the consent proof the run's own word needs.
    ConsentMissing,
    /// The workflow is not on the allow list at the asked commit.
    WorkflowNotAllowed,
    /// The answer belongs to another commit than the one asked for.
    CommitMismatch,
    /// The state may not change this way.
    StateChange,
}
