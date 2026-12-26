extern crate std;

use crate::{Escrow, EscrowClient, EscrowError, Status};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

struct Setup<'a> {
    env: Env,
    escrow: EscrowClient<'a>,
    token: TokenClient<'a>,
    alice: Address,
    bob: Address,
}

fn setup<'a>() -> Setup<'a> {
    let env = Env::default();
    env.mock_all_auths();
    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    StellarAssetClient::new(&env, &sac.address()).mint(&alice, &1_000);
    let id = env.register(Escrow, (sac.address(),));
    Setup {
        escrow: EscrowClient::new(&env, &id),
        token: TokenClient::new(&env, &sac.address()),
        env,
        alice,
        bob,
    }
}

#[test]
fn deposit_then_release_pays_the_beneficiary() {
    let s = setup();
    let id = s.escrow.deposit(&s.alice, &s.bob, &300, &100);
    assert_eq!(s.escrow.held(), 300);
    assert_eq!(s.token.balance(&s.escrow.address), 300);
    s.escrow.release(&id);
    assert_eq!(s.token.balance(&s.bob), 300);
    assert_eq!(s.escrow.held(), 0);
    assert_eq!(s.escrow.deal(&id).unwrap().status, Status::Released);
}

#[test]
fn a_deal_pays_out_once() {
    let s = setup();
    let id = s.escrow.deposit(&s.alice, &s.bob, &300, &100);
    s.escrow.release(&id);
    assert_eq!(
        s.escrow.try_release(&id),
        Err(Ok(EscrowError::AlreadySettled.into()))
    );
    s.env.ledger().set_sequence_number(101);
    assert_eq!(
        s.escrow.try_refund(&id),
        Err(Ok(EscrowError::AlreadySettled.into()))
    );
}

#[test]
fn refund_waits_for_the_deadline() {
    let s = setup();
    let id = s.escrow.deposit(&s.alice, &s.bob, &300, &100);
    s.env.ledger().set_sequence_number(100);
    assert_eq!(
        s.escrow.try_refund(&id),
        Err(Ok(EscrowError::DeadlineNotPassed.into()))
    );
    s.env.ledger().set_sequence_number(101);
    s.escrow.refund(&id);
    assert_eq!(s.token.balance(&s.alice), 1_000);
    assert_eq!(s.escrow.held(), 0);
}

#[test]
fn bad_inputs_are_rejected() {
    let s = setup();
    assert_eq!(
        s.escrow.try_deposit(&s.alice, &s.bob, &0, &100),
        Err(Ok(EscrowError::NonPositiveAmount.into()))
    );
    assert_eq!(
        s.escrow.try_release(&7),
        Err(Ok(EscrowError::NoSuchDeal.into()))
    );
    // More than the depositor holds: the token refuses the transfer.
    assert!(s
        .escrow
        .try_deposit(&s.alice, &s.bob, &1_001, &100)
        .is_err());
    assert_eq!(s.escrow.held(), 0);
}
