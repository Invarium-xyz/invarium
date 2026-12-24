use core::marker::PhantomData;

use invarium::{Actors, Invariant, Outcome, Scenario};
use soroban_sdk::{testutils::Ledger, token::TokenClient, Address, Env};

use crate::{invariants, Action, Model};

/// How many accounts the SEP-41 scenario uses. Small on purpose: with four
/// accounts, random actions often hit the same pair twice.
pub const ACTORS: usize = 4;

/// Connects a token contract to the suite.
///
/// SEP-41 covers transfers, allowances and burns, but not how a token is
/// created or minted, so those two steps come from you.
pub trait Sep41Target {
    /// Registers the token in `env` and returns its address.
    fn deploy(env: &Env) -> Address;

    /// Mints `amount` to `to`. Return `Err` with a short reason if the token
    /// rejected the call.
    fn mint(env: &Env, token: &Address, to: &Address, amount: i128) -> Result<(), String>;
}

/// The SEP-41 scenario for token `T`.
pub struct Sep41<T> {
    model: Model,
    _target: PhantomData<T>,
}

impl<T: Sep41Target> Scenario for Sep41<T> {
    type Action = Action;
    type Model = Model;

    fn setup(env: &Env) -> Self {
        let token = T::deploy(env);
        let actors = Actors::generate(env, ACTORS);
        Self {
            model: Model::new(token, actors, env.ledger().sequence()),
            _target: PhantomData,
        }
    }

    fn apply(&mut self, env: &Env, action: &Action) -> Outcome {
        let m = &mut self.model;
        let client = TokenClient::new(env, &m.token);
        let a = |i: u8| m.actors.get(i).clone();

        // Each arm calls the token, then updates the model with what a
        // correct token would have done. The model never looks at the
        // token's answer: invariants compare the two afterwards.
        match *action {
            Action::Mint { to, amount } => {
                let result = T::mint(env, &m.token, &a(to), amount);
                let t = m.idx(to);
                m.mint(t, amount);
                match result {
                    Ok(()) => Outcome::Ok,
                    Err(why) => Outcome::Rejected(why),
                }
            }
            Action::Transfer { from, to, amount } => {
                let result = client.try_transfer(&a(from), a(to), &amount);
                let (f, t) = (m.idx(from), m.idx(to));
                m.transfer(f, t, amount);
                outcome(result)
            }
            Action::Approve {
                from,
                spender,
                amount,
                live_for,
            } => {
                let live_until = m.ledger.saturating_add_signed(live_for);
                let result = client.try_approve(&a(from), &a(spender), &amount, &live_until);
                let (f, s) = (m.idx(from), m.idx(spender));
                m.approve(f, s, amount, live_until);
                outcome(result)
            }
            Action::TransferFrom {
                spender,
                from,
                to,
                amount,
            } => {
                let result = client.try_transfer_from(&a(spender), &a(from), &a(to), &amount);
                let (s, f, t) = (m.idx(spender), m.idx(from), m.idx(to));
                m.transfer_from(s, f, t, amount);
                outcome(result)
            }
            Action::Burn { from, amount } => {
                let result = client.try_burn(&a(from), &amount);
                let f = m.idx(from);
                m.burn(f, amount);
                outcome(result)
            }
            Action::BurnFrom {
                spender,
                from,
                amount,
            } => {
                let result = client.try_burn_from(&a(spender), &a(from), &amount);
                let (s, f) = (m.idx(spender), m.idx(from));
                m.burn_from(s, f, amount);
                outcome(result)
            }
            Action::AdvanceLedger(by) => {
                let next = m.ledger.saturating_add(by);
                env.ledger().set_sequence_number(next);
                m.ledger = next;
                Outcome::Ok
            }
        }
    }

    fn model(&self) -> &Model {
        &self.model
    }

    fn invariants(&self) -> Vec<Box<dyn Invariant<Model>>> {
        invariants::all()
    }

    fn describe(&self, action: &Action) -> String {
        let n = |i: u8| self.model.actors.name(i);
        match *action {
            Action::Mint { to, amount } => format!("mint {amount} to {}", n(to)),
            Action::Transfer { from, to, amount } => {
                format!("transfer {amount} from {} to {}", n(from), n(to))
            }
            Action::Approve {
                from,
                spender,
                amount,
                live_for,
            } => format!(
                "{} approves {} for {amount}, live for {live_for} ledgers",
                n(from),
                n(spender)
            ),
            Action::TransferFrom {
                spender,
                from,
                to,
                amount,
            } => format!(
                "{} moves {amount} from {} to {} using an allowance",
                n(spender),
                n(from),
                n(to)
            ),
            Action::Burn { from, amount } => format!("burn {amount} from {}", n(from)),
            Action::BurnFrom {
                spender,
                from,
                amount,
            } => format!(
                "{} burns {amount} from {} using an allowance",
                n(spender),
                n(from)
            ),
            Action::AdvanceLedger(by) => format!("advance the ledger by {by}"),
        }
    }
}

/// Turns a `try_` client result into an [`Outcome`].
fn outcome<T, E1: core::fmt::Debug, E2: core::fmt::Debug>(
    result: Result<T, Result<E1, E2>>,
) -> Outcome {
    match result {
        Ok(_) => Outcome::Ok,
        Err(Ok(e)) => Outcome::Rejected(format!("{e:?}")),
        Err(Err(e)) => Outcome::Rejected(format!("{e:?}")),
    }
}
