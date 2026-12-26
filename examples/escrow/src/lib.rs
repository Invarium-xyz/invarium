//! A minimal token escrow.
//!
//! A depositor locks tokens for a beneficiary until a deadline. Before or
//! after the deadline the depositor can release the funds to the
//! beneficiary; once the deadline has passed the depositor can take them
//! back instead. Each deal pays out once.
//!
//! Written for Invarium as a small, readable, known-good target. It is not
//! audited and not meant for deployment.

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
pub enum EscrowError {
    NonPositiveAmount = 1,
    NoSuchDeal = 2,
    AlreadySettled = 3,
    DeadlineNotPassed = 4,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Open,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deal {
    pub depositor: Address,
    pub beneficiary: Address,
    pub amount: i128,
    pub deadline: u32,
    pub status: Status,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    NextId,
    Held,
    Deal(u32),
}

#[contract]
pub struct Escrow;

#[contractimpl]
impl Escrow {
    pub fn __constructor(env: Env, token: Address) {
        let store = env.storage().instance();
        store.set(&DataKey::Token, &token);
        store.set(&DataKey::NextId, &0u32);
        store.set(&DataKey::Held, &0i128);
    }

    /// Locks `amount` from `depositor` for `beneficiary` and returns the
    /// deal's id.
    pub fn deposit(
        env: Env,
        depositor: Address,
        beneficiary: Address,
        amount: i128,
        deadline: u32,
    ) -> u32 {
        depositor.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, EscrowError::NonPositiveAmount);
        }
        token(&env).transfer(&depositor, env.current_contract_address(), &amount);

        let store = env.storage().instance();
        let id: u32 = store.get(&DataKey::NextId).unwrap();
        store.set(&DataKey::NextId, &(id + 1));
        add_held(&env, amount);
        write_deal(
            &env,
            id,
            &Deal {
                depositor,
                beneficiary,
                amount,
                deadline,
                status: Status::Open,
            },
        );
        id
    }

    /// Pays an open deal to its beneficiary. Only the depositor can release.
    pub fn release(env: Env, id: u32) {
        let mut deal = open_deal(&env, id);
        deal.depositor.require_auth();
        deal.status = Status::Released;
        write_deal(&env, id, &deal);
        add_held(&env, -deal.amount);
        token(&env).transfer(
            &env.current_contract_address(),
            &deal.beneficiary,
            &deal.amount,
        );
    }

    /// Returns an open deal to its depositor once the deadline has passed.
    pub fn refund(env: Env, id: u32) {
        let mut deal = open_deal(&env, id);
        deal.depositor.require_auth();
        if env.ledger().sequence() <= deal.deadline {
            panic_with_error!(&env, EscrowError::DeadlineNotPassed);
        }
        deal.status = Status::Refunded;
        write_deal(&env, id, &deal);
        add_held(&env, -deal.amount);
        token(&env).transfer(
            &env.current_contract_address(),
            &deal.depositor,
            &deal.amount,
        );
    }

    pub fn deal(env: Env, id: u32) -> Option<Deal> {
        env.storage().persistent().get(&DataKey::Deal(id))
    }

    /// Total amount locked in open deals.
    pub fn held(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Held).unwrap()
    }
}

fn token(env: &Env) -> TokenClient<'_> {
    let address: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    TokenClient::new(env, &address)
}

fn add_held(env: &Env, delta: i128) {
    let store = env.storage().instance();
    let held: i128 = store.get(&DataKey::Held).unwrap();
    store.set(&DataKey::Held, &(held + delta));
    store.extend_ttl(THRESHOLD, TTL);
}

fn open_deal(env: &Env, id: u32) -> Deal {
    let deal: Deal = env
        .storage()
        .persistent()
        .get(&DataKey::Deal(id))
        .unwrap_or_else(|| panic_with_error!(env, EscrowError::NoSuchDeal));
    if deal.status != Status::Open {
        panic_with_error!(env, EscrowError::AlreadySettled);
    }
    deal
}

fn write_deal(env: &Env, id: u32, deal: &Deal) {
    let key = DataKey::Deal(id);
    env.storage().persistent().set(&key, deal);
    env.storage().persistent().extend_ttl(&key, THRESHOLD, TTL);
}

#[cfg(test)]
mod test;
