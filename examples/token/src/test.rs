extern crate std;

use crate::{Token, TokenClient as AdminClient, TokenError};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::TokenClient,
    Address, Env, String,
};

struct Setup<'a> {
    env: Env,
    admin: AdminClient<'a>,
    token: TokenClient<'a>,
    alice: Address,
    bob: Address,
    carol: Address,
}

fn setup<'a>() -> Setup<'a> {
    let env = Env::default();
    env.mock_all_auths();
    let admin_addr = Address::generate(&env);
    let id = env.register(
        Token,
        (
            admin_addr,
            7u32,
            String::from_str(&env, "Test"),
            String::from_str(&env, "TST"),
        ),
    );
    let admin = AdminClient::new(&env, &id);
    let token = TokenClient::new(&env, &id);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);
    Setup {
        env,
        admin,
        token,
        alice,
        bob,
        carol,
    }
}

#[test]
fn metadata() {
    let s = setup();
    assert_eq!(s.token.decimals(), 7);
    assert_eq!(s.token.name(), String::from_str(&s.env, "Test"));
    assert_eq!(s.token.symbol(), String::from_str(&s.env, "TST"));
}

#[test]
fn mint_and_transfer() {
    let s = setup();
    s.admin.mint(&s.alice, &1_000);
    s.token.transfer(&s.alice, &s.bob, &300);
    assert_eq!(s.token.balance(&s.alice), 700);
    assert_eq!(s.token.balance(&s.bob), 300);
}

#[test]
fn self_transfer_keeps_balance() {
    let s = setup();
    s.admin.mint(&s.alice, &50);
    s.token.transfer(&s.alice, &s.alice, &50);
    assert_eq!(s.token.balance(&s.alice), 50);
}

#[test]
fn transfer_more_than_balance_fails_and_changes_nothing() {
    let s = setup();
    s.admin.mint(&s.alice, &10);
    let res = s.token.try_transfer(&s.alice, &s.bob, &11);
    assert_eq!(res, Err(Ok(TokenError::InsufficientBalance.into())));
    assert_eq!(s.token.balance(&s.alice), 10);
    assert_eq!(s.token.balance(&s.bob), 0);
}

#[test]
fn negative_amounts_are_rejected() {
    let s = setup();
    s.admin.mint(&s.alice, &10);
    let res = s.token.try_transfer(&s.alice, &s.bob, &-1);
    assert_eq!(res, Err(Ok(TokenError::NegativeAmount.into())));
}

#[test]
fn approve_and_transfer_from() {
    let s = setup();
    s.admin.mint(&s.alice, &1_000);
    s.token.approve(&s.alice, &s.bob, &400, &200);
    s.token.transfer_from(&s.bob, &s.alice, &s.carol, &150);
    assert_eq!(s.token.allowance(&s.alice, &s.bob), 250);
    assert_eq!(s.token.balance(&s.alice), 850);
    assert_eq!(s.token.balance(&s.carol), 150);
}

#[test]
fn approve_overwrites_instead_of_adding() {
    let s = setup();
    s.token.approve(&s.alice, &s.bob, &400, &200);
    s.token.approve(&s.alice, &s.bob, &100, &200);
    assert_eq!(s.token.allowance(&s.alice, &s.bob), 100);
}

#[test]
fn expired_allowance_reads_as_zero_and_cannot_be_spent() {
    let s = setup();
    s.admin.mint(&s.alice, &1_000);
    s.token.approve(&s.alice, &s.bob, &400, &100);
    s.env.ledger().set_sequence_number(101);
    assert_eq!(s.token.allowance(&s.alice, &s.bob), 0);
    let res = s.token.try_transfer_from(&s.bob, &s.alice, &s.carol, &1);
    assert_eq!(res, Err(Ok(TokenError::InsufficientAllowance.into())));
}

#[test]
fn approve_in_the_past_is_rejected() {
    let s = setup();
    s.env.ledger().set_sequence_number(50);
    let res = s.token.try_approve(&s.alice, &s.bob, &10, &49);
    assert_eq!(res, Err(Ok(TokenError::InvalidExpiration.into())));
    // Clearing an allowance with an old ledger is allowed.
    s.token.approve(&s.alice, &s.bob, &0, &49);
}

#[test]
fn burn_and_burn_from() {
    let s = setup();
    s.admin.mint(&s.alice, &1_000);
    s.token.burn(&s.alice, &100);
    s.token.approve(&s.alice, &s.bob, &50, &200);
    s.token.burn_from(&s.bob, &s.alice, &50);
    assert_eq!(s.token.balance(&s.alice), 850);
    assert_eq!(s.token.allowance(&s.alice, &s.bob), 0);
}

#[test]
fn only_admin_can_mint() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let id = env.register(
        Token,
        (
            admin.clone(),
            7u32,
            String::from_str(&env, "Test"),
            String::from_str(&env, "TST"),
        ),
    );
    let client = AdminClient::new(&env, &id);
    let alice = Address::generate(&env);
    // No auths mocked: the admin's signature is missing.
    assert!(client.try_mint(&alice, &1).is_err());
}

#[test]
fn long_allowance_survives_past_the_minimum_temporary_ttl() {
    // Regression: found by Invarium's random check. The allowance used to
    // keep the minimum temporary-storage TTL and disappear early.
    let s = setup();
    s.admin.mint(&s.alice, &1_000);
    s.token.approve(&s.alice, &s.bob, &371, &100);
    s.env.ledger().set_sequence_number(90);
    assert_eq!(s.token.allowance(&s.alice, &s.bob), 371);
    s.token.transfer_from(&s.bob, &s.alice, &s.carol, &371);
    assert_eq!(s.token.balance(&s.carol), 371);
}
