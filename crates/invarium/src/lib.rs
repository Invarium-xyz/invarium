//! Invarium core.
//!
//! A [`Scenario`] wraps a contract under test. It turns abstract actions
//! (mint, transfer, release, claim, ...) into contract calls, and keeps a
//! shadow model of what the contract's state *should* be. After every action
//! the driver ([`run`]) checks each [`Invariant`] against the model and the
//! real contract, and stops at the first [`Violation`].
//!
//! Pattern crates (`invarium-sep41`, `invarium-escrow`, `invarium-vesting`)
//! provide ready-made scenarios and invariants built on these pieces.

#![forbid(unsafe_code)]

mod actors;
mod driver;
mod invariant;
pub mod random;

pub use actors::Actors;
pub use driver::{run, Failure, Outcome, Scenario, Step, Trace};
pub use invariant::{Invariant, Violation};
pub use random::{explore, shrink, Counterexample, Rng};

/// Re-exported so pattern crates and users agree on one SDK version.
pub use soroban_sdk;
