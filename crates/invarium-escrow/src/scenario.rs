use core::marker::PhantomData;

use invarium::{Actors, Invariant, Outcome, Rng, Scenario};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::StellarAssetClient,
    Address, Env,
};

use crate::{invariants, Model};

pub const ACTORS: usize = 4;
/// Every actor starts with this many tokens.
pub const STARTING_BALANCE: i128 = 1_000;

/// Connects an escrow contract to the suite.
pub trait EscrowTarget {
    /// Registers the escrow, which holds funds in `token`.
    fn deploy(env: &Env, token: &Address) -> Address;

    /// Locks `amount` from `depositor` for `beneficiary` until `deadline`
    /// and returns the deal's id.
    fn deposit(
        env: &Env,
        escrow: &Address,
        depositor: &Address,
        beneficiary: &Address,
        amount: i128,
        deadline: u32,
    ) -> Result<u32, String>;

    /// Pays deal `id` to its beneficiary.
    fn release(env: &Env, escrow: &Address, id: u32) -> Result<(), String>;

    /// Returns deal `id` to its depositor (only after the deadline).
    fn refund(env: &Env, escrow: &Address, id: u32) -> Result<(), String>;
}

/// One step against an escrow. `deal` picks among the deals created so
/// far, wrapping around.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Deposit {
        from: u8,
        to: u8,
        amount: i128,
        /// Ledgers from now until the deadline.
        lasts: u32,
    },
    Release {
        deal: u8,
    },
    Refund {
        deal: u8,
    },
    AdvanceLedger(u32),
}

/// The escrow scenario for contract `T`.
pub struct Escrow<T> {
    model: Model,
    _target: PhantomData<T>,
}

/// Id passed to the contract when an action points at a deal it never
/// created. A correct escrow rejects it.
const MISSING_ID: u32 = u32::MAX;

impl<T: EscrowTarget> Scenario for Escrow<T> {
    type Action = Action;
    type Model = Model;

    fn setup(env: &Env) -> Self {
        let sac = env.register_stellar_asset_contract_v2(Address::generate(env));
        let token = sac.address();
        let actors = Actors::generate(env, ACTORS);
        let minter = StellarAssetClient::new(env, &token);
        for a in actors.iter() {
            minter.mint(a, &STARTING_BALANCE);
        }
        let escrow = T::deploy(env, &token);
        Self {
            model: Model {
                escrow,
                token,
                balances: vec![STARTING_BALANCE; actors.len()],
                actors,
                deals: Vec::new(),
                held: 0,
                ledger: env.ledger().sequence(),
            },
            _target: PhantomData,
        }
    }

    fn apply(&mut self, env: &Env, action: &Action) -> Outcome {
        let m = &mut self.model;
        match *action {
            Action::Deposit {
                from,
                to,
                amount,
                lasts,
            } => {
                let deadline = m.ledger.saturating_add(lasts);
                let (f, t) = (m.idx(from), m.idx(to));
                let result = T::deposit(
                    env,
                    &m.escrow,
                    m.actors.get(from),
                    m.actors.get(to),
                    amount,
                    deadline,
                );
                if m.deposit(f, t, amount, deadline) {
                    if let (Ok(id), Some(deal)) = (&result, m.deals.last_mut()) {
                        deal.contract_id = Some(*id);
                    }
                }
                outcome(result.map(|_| ()))
            }
            Action::Release { deal } => {
                let i = m.deal_index(deal);
                let id = i.and_then(|i| m.deals[i].contract_id).unwrap_or(MISSING_ID);
                let result = T::release(env, &m.escrow, id);
                m.release(i);
                outcome(result)
            }
            Action::Refund { deal } => {
                let i = m.deal_index(deal);
                let id = i.and_then(|i| m.deals[i].contract_id).unwrap_or(MISSING_ID);
                let result = T::refund(env, &m.escrow, id);
                m.refund(i);
                outcome(result)
            }
            Action::AdvanceLedger(by) => {
                m.ledger = m.ledger.saturating_add(by);
                env.ledger().set_sequence_number(m.ledger);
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
        let m = &self.model;
        let deal = |d: u8| match m.deal_index(d) {
            Some(i) => format!("deal #{}", i + 1),
            None => "a deal that doesn't exist".to_string(),
        };
        match *action {
            Action::Deposit {
                from,
                to,
                amount,
                lasts,
            } => format!(
                "{} deposits {amount} for {}, deadline in {lasts} ledgers",
                m.actors.name(from),
                m.actors.name(to)
            ),
            Action::Release { deal: d } => format!("release {}", deal(d)),
            Action::Refund { deal: d } => format!("refund {}", deal(d)),
            Action::AdvanceLedger(by) => format!("advance the ledger by {by}"),
        }
    }
}

fn outcome(result: Result<(), String>) -> Outcome {
    match result {
        Ok(()) => Outcome::Ok,
        Err(why) => Outcome::Rejected(why),
    }
}

/// One random escrow action.
pub fn random_action(rng: &mut Rng) -> Action {
    let who = |rng: &mut Rng| rng.below(ACTORS as u64) as u8;
    match rng.below(100) {
        0..=34 => Action::Deposit {
            from: who(rng),
            to: who(rng),
            amount: if rng.chance(5) {
                rng.range_i128(-5, 0)
            } else {
                rng.range_i128(1, 600)
            },
            lasts: rng.below(20) as u32,
        },
        35..=59 => Action::Release { deal: rng.byte() },
        60..=84 => Action::Refund { deal: rng.byte() },
        _ => Action::AdvanceLedger(rng.below(12) as u32),
    }
}
