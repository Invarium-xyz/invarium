//! DELIBERATELY BROKEN. Do not use.
//!
//! A copy of `examples/token` with one bug: `approve` adds the new amount to
//! whatever allowance is left instead of replacing it. Lowering an
//! allowance therefore raises it. Invarium's `allowances-match` invariant
//! must catch it.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token::TokenInterface,
    Address, Env, MuxedAddress, String,
};

/// Instance storage is bumped to this many ledgers when it gets close to
/// expiring (about 30 days at 5 seconds per ledger).
const INSTANCE_TTL: u32 = 518_400;
const INSTANCE_THRESHOLD: u32 = INSTANCE_TTL - 17_280;
const BALANCE_TTL: u32 = 518_400;
const BALANCE_THRESHOLD: u32 = BALANCE_TTL - 17_280;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TokenError {
    NegativeAmount = 1,
    InsufficientBalance = 2,
    InsufficientAllowance = 3,
    InvalidExpiration = 4,
    Overflow = 5,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Decimals,
    Name,
    Symbol,
    Balance(Address),
    Allowance(Address, Address),
}

#[contracttype]
#[derive(Clone)]
struct AllowanceValue {
    amount: i128,
    live_until_ledger: u32,
}

#[contract]
pub struct AdditiveApproveToken;

#[contractimpl]
impl AdditiveApproveToken {
    pub fn __constructor(env: Env, admin: Address, decimals: u32, name: String, symbol: String) {
        let store = env.storage().instance();
        store.set(&DataKey::Admin, &admin);
        store.set(&DataKey::Decimals, &decimals);
        store.set(&DataKey::Name, &name);
        store.set(&DataKey::Symbol, &symbol);
    }

    /// Creates `amount` new tokens for `to`. Only the admin can mint.
    pub fn mint(env: Env, to: Address, amount: i128) {
        check_amount(&env, amount);
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        bump_instance(&env);
        receive(&env, &to, amount);
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }
}

#[contractimpl]
impl TokenInterface for AdditiveApproveToken {
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        read_allowance(&env, &from, &spender).amount
    }

    fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        from.require_auth();
        check_amount(&env, amount);
        bump_instance(&env);
        // BUG: approve should replace the allowance, not add to it.
        let left = read_allowance(&env, &from, &spender).amount;
        write_allowance(&env, &from, &spender, left + amount, live_until_ledger);
    }

    fn balance(env: Env, id: Address) -> i128 {
        read_balance(&env, &id)
    }

    fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        from.require_auth();
        check_amount(&env, amount);
        bump_instance(&env);
        spend(&env, &from, amount);
        receive(&env, &to.address(), amount);
    }

    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        check_amount(&env, amount);
        bump_instance(&env);
        spend_allowance(&env, &from, &spender, amount);
        spend(&env, &from, amount);
        receive(&env, &to, amount);
    }

    fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        check_amount(&env, amount);
        bump_instance(&env);
        spend(&env, &from, amount);
    }

    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        check_amount(&env, amount);
        bump_instance(&env);
        spend_allowance(&env, &from, &spender, amount);
        spend(&env, &from, amount);
    }

    fn decimals(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Decimals).unwrap()
    }

    fn name(env: Env) -> String {
        env.storage().instance().get(&DataKey::Name).unwrap()
    }

    fn symbol(env: Env) -> String {
        env.storage().instance().get(&DataKey::Symbol).unwrap()
    }
}

fn check_amount(env: &Env, amount: i128) {
    if amount < 0 {
        panic_with_error!(env, TokenError::NegativeAmount);
    }
}

fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_THRESHOLD, INSTANCE_TTL);
}

fn read_balance(env: &Env, id: &Address) -> i128 {
    let key = DataKey::Balance(id.clone());
    match env.storage().persistent().get::<_, i128>(&key) {
        Some(balance) => {
            env.storage()
                .persistent()
                .extend_ttl(&key, BALANCE_THRESHOLD, BALANCE_TTL);
            balance
        }
        None => 0,
    }
}

fn write_balance(env: &Env, id: &Address, amount: i128) {
    let key = DataKey::Balance(id.clone());
    env.storage().persistent().set(&key, &amount);
    env.storage()
        .persistent()
        .extend_ttl(&key, BALANCE_THRESHOLD, BALANCE_TTL);
}

fn receive(env: &Env, id: &Address, amount: i128) {
    let balance = read_balance(env, id);
    let new = balance
        .checked_add(amount)
        .unwrap_or_else(|| panic_with_error!(env, TokenError::Overflow));
    write_balance(env, id, new);
}

fn spend(env: &Env, id: &Address, amount: i128) {
    let balance = read_balance(env, id);
    if balance < amount {
        panic_with_error!(env, TokenError::InsufficientBalance);
    }
    write_balance(env, id, balance - amount);
}

fn read_allowance(env: &Env, from: &Address, spender: &Address) -> AllowanceValue {
    let key = DataKey::Allowance(from.clone(), spender.clone());
    match env.storage().temporary().get::<_, AllowanceValue>(&key) {
        // An expired allowance counts as zero, as SEP-41 requires.
        Some(a) if a.live_until_ledger >= env.ledger().sequence() => a,
        Some(a) => AllowanceValue {
            amount: 0,
            live_until_ledger: a.live_until_ledger,
        },
        None => AllowanceValue {
            amount: 0,
            live_until_ledger: 0,
        },
    }
}

fn write_allowance(
    env: &Env,
    from: &Address,
    spender: &Address,
    amount: i128,
    live_until_ledger: u32,
) {
    let current = env.ledger().sequence();
    if amount > 0 && live_until_ledger < current {
        panic_with_error!(env, TokenError::InvalidExpiration);
    }
    let key = DataKey::Allowance(from.clone(), spender.clone());
    env.storage().temporary().set(
        &key,
        &AllowanceValue {
            amount,
            live_until_ledger,
        },
    );
    if amount > 0 {
        // extend_ttl only acts when the TTL is below the threshold, so the
        // threshold must be the full lifetime too, or the entry keeps the
        // network's minimum TTL and vanishes before live_until_ledger.
        let live_for = live_until_ledger - current;
        env.storage()
            .temporary()
            .extend_ttl(&key, live_for, live_for);
    }
}

fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
    let allowance = read_allowance(env, from, spender);
    if allowance.amount < amount {
        panic_with_error!(env, TokenError::InsufficientAllowance);
    }
    if amount > 0 {
        write_allowance(
            env,
            from,
            spender,
            allowance.amount - amount,
            allowance.live_until_ledger,
        );
    }
}
