//! The native rules of the runners module: the part of a dispatch that the sheet (`commands.toml`) cannot say.
//!
//! Pattern: Specification - each rule is a pure decision over plain values that the composition root reads out of the host; nothing here talks to
//! a runner, a network or the host. A runner kind (local, github-actions, later fs-server) is a small package that answers the dispatch words; the
//! rules here are the same for every kind. No dependency.

pub mod admit;
pub mod commit;
pub mod name;
pub mod refusal;
pub mod send;
pub mod state;

pub use refusal::Refusal;
