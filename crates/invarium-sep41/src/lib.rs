//! Invarium suite for SEP-41 tokens.
//!
//! The suite drives any token that implements the SEP-41 interface through
//! sequences of [`Action`]s, tracks what a correct token would hold in a
//! [`Model`], and checks the token against the model after every step.
//!
//! ```ignore
//! use invarium_sep41::{Action, Sep41, Sep41Target};
//!
//! struct MyToken;
//! impl Sep41Target for MyToken {
//!     fn deploy(env: &Env) -> Address { /* env.register(...) */ }
//!     fn mint(env: &Env, token: &Address, to: &Address, amount: i128) -> Result<(), String> {
//!         /* call your token's mint */
//!     }
//! }
//!
//! invarium::run::<Sep41<MyToken>>(&[
//!     Action::Mint { to: 0, amount: 100 },
//!     Action::Transfer { from: 0, to: 1, amount: 40 },
//! ])
//! .unwrap();
//! ```

#![forbid(unsafe_code)]

mod action;
mod check;
pub mod invariants;
mod model;
mod scenario;

pub use action::Action;
pub use check::{check, random_action, Check, DEFAULT_SEED};
pub use model::{Allowance, Model};
pub use scenario::{Sep41, Sep41Target, ACTORS};
