//! Invarium suite for SEP-41 tokens.
//!
//! The suite drives any token that implements the SEP-41 interface through
//! sequences of [`Action`]s, tracks what a correct token would hold in a
//! [`Model`], and checks the token against the model after every step.

#![forbid(unsafe_code)]

mod action;
mod model;

pub use action::Action;
pub use model::{Allowance, Model};
