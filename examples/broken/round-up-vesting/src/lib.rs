//! DELIBERATELY BROKEN. Do not use.
//!
//! A copy of `examples/vesting` with one bug: the vested amount is rounded
//! up instead of down, so claims run ahead of the schedule by up to one
//! unit. Invarium's `claimed-within-vested` invariant must catch it.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token::TokenClient,
    Address, Env,
};

const TTL: u32 = 518_400;
const THRESHOLD: u32 = TTL - 17_280;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VestingError {
    BadSchedule = 1,
    NothingToClaim = 2,
}

/// When and how much vests. Ledger numbers, inclusive of `cliff`.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Schedule {
    pub total: i128,
    pub start: u32,
    pub cliff: u32,
    pub end: u32,
}

impl Schedule {
    /// The amount vested at `ledger`.
    pub fn vested_at(&self, ledger: u32) -> i128 {
        if ledger < self.cliff {
            0
        } else if ledger >= self.end {
            self.total
        } else {
            // BUG: rounds up, so the beneficiary can claim slightly more
            // than has vested.
            let span = (self.end - self.start) as i128;
            (self.total * (ledger - self.start) as i128 + span - 1) / span
        }
    }
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    Beneficiary,
    Schedule,
    Claimed,
}

#[contract]
pub struct RoundUpVesting;

#[contractimpl]
impl RoundUpVesting {
    pub fn __constructor(env: Env, token: Address, beneficiary: Address, schedule: Schedule) {
        if schedule.total <= 0
            || schedule.start >= schedule.end
            || schedule.cliff < schedule.start
            || schedule.cliff > schedule.end
        {
            panic_with_error!(&env, VestingError::BadSchedule);
        }
        let store = env.storage().instance();
        store.set(&DataKey::Token, &token);
        store.set(&DataKey::Beneficiary, &beneficiary);
        store.set(&DataKey::Schedule, &schedule);
        store.set(&DataKey::Claimed, &0i128);
    }

    /// The amount vested at the current ledger.
    pub fn vested(env: Env) -> i128 {
        schedule(&env).vested_at(env.ledger().sequence())
    }

    /// The amount already paid out.
    pub fn claimed(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Claimed).unwrap()
    }

    /// Pays the beneficiary everything vested and not yet claimed, and
    /// returns the amount paid.
    pub fn claim(env: Env) -> i128 {
        let store = env.storage().instance();
        let beneficiary: Address = store.get(&DataKey::Beneficiary).unwrap();
        beneficiary.require_auth();
        let claimed: i128 = store.get(&DataKey::Claimed).unwrap();
        let due = Self::vested(env.clone()) - claimed;
        if due <= 0 {
            panic_with_error!(&env, VestingError::NothingToClaim);
        }
        store.set(&DataKey::Claimed, &(claimed + due));
        store.extend_ttl(THRESHOLD, TTL);
        let token: Address = store.get(&DataKey::Token).unwrap();
        TokenClient::new(&env, &token).transfer(
            &env.current_contract_address(),
            &beneficiary,
            &due,
        );
        due
    }
}

fn schedule(env: &Env) -> Schedule {
    env.storage().instance().get(&DataKey::Schedule).unwrap()
}
