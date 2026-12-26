//! Invarium suite for escrow contracts.
//!
//! Escrows have no standard interface, so you connect yours through
//! [`EscrowTarget`]: deploy, deposit, release and refund. The suite funds
//! four accounts with a test Stellar Asset Contract token, drives your
//! escrow through random deposits, releases, refunds and ledger advances,
//! and checks after every step that no money is created, lost or paid out
//! twice.
//!
//! The rules a correct escrow follows here: a deposit needs a positive
//! amount the depositor holds; a deal pays out exactly once, by release
//! at any time or by refund after its deadline.

#![forbid(unsafe_code)]

pub mod invariants;
mod model;
mod scenario;

pub use model::{DealModel, DealStatus, Model};
pub use scenario::{random_action, Action, Escrow, EscrowTarget, ACTORS, STARTING_BALANCE};
