//! Invarium suite for vesting contracts.
//!
//! Connect your contract through [`VestingTarget`]. The suite deploys it
//! with a linear schedule with a cliff ([`DEFAULT_SCHEDULE`]), funds it
//! with a test Stellar Asset Contract token, then mixes claims with ledger
//! advances and checks after every step that the beneficiary never holds
//! more than has vested and that no tokens appear or vanish.
//!
//! The rules a correct contract follows here: nothing vests before the
//! cliff; from the cliff on, the vested amount is `total * (now - start) /
//! (end - start)` rounded down; everything has vested at `end`; and a claim
//! pays exactly what has vested and not been paid.

#![forbid(unsafe_code)]

use core::marker::PhantomData;

use invarium::{Actors, Invariant, Outcome, Rng, Scenario, Violation};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

/// A vesting schedule, in ledger numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub total: i128,
    pub start: u32,
    pub cliff: u32,
    pub end: u32,
}

impl Schedule {
    /// What a correct contract has vested at `ledger`.
    pub fn vested_at(&self, ledger: u32) -> i128 {
        if ledger < self.cliff {
            0
        } else if ledger >= self.end {
            self.total
        } else {
            self.total * (ledger - self.start) as i128 / (self.end - self.start) as i128
        }
    }
}

/// The schedule the suite deploys with. The odd total makes rounding
/// mistakes show up on most ledgers.
pub const DEFAULT_SCHEDULE: Schedule = Schedule {
    total: 10_007,
    start: 10,
    cliff: 40,
    end: 110,
};

/// Connects a vesting contract to the suite.
pub trait VestingTarget {
    /// Registers the contract for `beneficiary` with `schedule`, holding
    /// funds in `token`. The suite mints `schedule.total` to it afterwards.
    fn deploy(env: &Env, token: &Address, beneficiary: &Address, schedule: Schedule) -> Address;

    /// Claims everything due to the beneficiary.
    fn claim(env: &Env, vesting: &Address) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Claim,
    AdvanceLedger(u32),
}

/// What a correct vesting contract and its token hold so far.
#[derive(Clone, Debug)]
pub struct Model {
    pub vesting: Address,
    pub token: Address,
    pub beneficiary: Address,
    pub schedule: Schedule,
    pub claimed: i128,
    pub ledger: u32,
}

impl Model {
    pub fn vested(&self) -> i128 {
        self.schedule.vested_at(self.ledger)
    }
}

/// The vesting scenario for contract `T`.
pub struct Vesting<T> {
    model: Model,
    _target: PhantomData<T>,
}

impl<T: VestingTarget> Scenario for Vesting<T> {
    type Action = Action;
    type Model = Model;

    fn setup(env: &Env) -> Self {
        let sac = env.register_stellar_asset_contract_v2(Address::generate(env));
        let token = sac.address();
        let beneficiary = Actors::generate(env, 1).get(0).clone();
        let schedule = DEFAULT_SCHEDULE;
        let vesting = T::deploy(env, &token, &beneficiary, schedule);
        StellarAssetClient::new(env, &token).mint(&vesting, &schedule.total);
        Self {
            model: Model {
                vesting,
                token,
                beneficiary,
                schedule,
                claimed: 0,
                ledger: env.ledger().sequence(),
            },
            _target: PhantomData,
        }
    }

    fn apply(&mut self, env: &Env, action: &Action) -> Outcome {
        let m = &mut self.model;
        match *action {
            Action::Claim => {
                let result = T::claim(env, &m.vesting);
                m.claimed = m.claimed.max(m.vested());
                match result {
                    Ok(()) => Outcome::Ok,
                    Err(why) => Outcome::Rejected(why),
                }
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
        vec![
            Box::new(ClaimedWithinVested),
            Box::new(ClaimsMatch),
            Box::new(VestingConserved),
        ]
    }

    fn describe(&self, action: &Action) -> String {
        match *action {
            Action::Claim => format!(
                "alice claims at ledger {} (vested {})",
                self.model.ledger,
                self.model.vested()
            ),
            Action::AdvanceLedger(by) => format!("advance the ledger by {by}"),
        }
    }
}

/// The beneficiary never holds more than has vested.
pub struct ClaimedWithinVested;

impl Invariant<Model> for ClaimedWithinVested {
    fn name(&self) -> &'static str {
        "claimed-within-vested"
    }

    fn check(&self, env: &Env, m: &Model) -> Result<(), Violation> {
        let paid = TokenClient::new(env, &m.token).balance(&m.beneficiary);
        if paid <= m.vested() {
            Ok(())
        } else {
            Err(Violation::new(
                self.name(),
                format!(
                    "the beneficiary holds more than has vested at ledger {}",
                    m.ledger
                ),
            )
            .values(format!("at most {}", m.vested()), paid))
        }
    }
}

/// After each claim the beneficiary holds exactly what had vested: claims
/// pay everything due, not less.
pub struct ClaimsMatch;

impl Invariant<Model> for ClaimsMatch {
    fn name(&self) -> &'static str {
        "claims-match"
    }

    fn check(&self, env: &Env, m: &Model) -> Result<(), Violation> {
        let paid = TokenClient::new(env, &m.token).balance(&m.beneficiary);
        Violation::check_eq(
            self.name(),
            "the amount paid to the beneficiary",
            m.claimed,
            paid,
        )
    }
}

/// The contract and the beneficiary together always hold the full total.
pub struct VestingConserved;

impl Invariant<Model> for VestingConserved {
    fn name(&self) -> &'static str {
        "vesting-conserved"
    }

    fn check(&self, env: &Env, m: &Model) -> Result<(), Violation> {
        let token = TokenClient::new(env, &m.token);
        let together = token.balance(&m.vesting) + token.balance(&m.beneficiary);
        Violation::check_eq(
            self.name(),
            "the contract's and beneficiary's balances together",
            m.schedule.total,
            together,
        )
    }
}

/// One random vesting action: claims mixed with ledger advances that
/// cross the cliff and the end.
pub fn random_action(rng: &mut Rng) -> Action {
    if rng.chance(40) {
        Action::Claim
    } else {
        Action::AdvanceLedger(rng.below(16) as u32)
    }
}
