extern crate std;

use crate::{Schedule, Vesting, VestingClient, VestingError};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

const SCHEDULE: Schedule = Schedule {
    total: 1_000,
    start: 10,
    cliff: 40,
    end: 110,
};

fn setup<'a>() -> (Env, VestingClient<'a>, TokenClient<'a>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    let beneficiary = Address::generate(&env);
    let id = env.register(Vesting, (sac.address(), beneficiary.clone(), SCHEDULE));
    StellarAssetClient::new(&env, &sac.address()).mint(&id, &SCHEDULE.total);
    let token = TokenClient::new(&env, &sac.address());
    (
        env.clone(),
        VestingClient::new(&env, &id),
        token,
        beneficiary,
    )
}

#[test]
fn nothing_before_the_cliff() {
    let (env, v, _, _) = setup();
    env.ledger().set_sequence_number(39);
    assert_eq!(v.vested(), 0);
    assert_eq!(v.try_claim(), Err(Ok(VestingError::NothingToClaim.into())));
}

#[test]
fn linear_from_start_once_past_the_cliff() {
    let (env, v, token, b) = setup();
    env.ledger().set_sequence_number(40);
    assert_eq!(v.vested(), 300);
    env.ledger().set_sequence_number(43);
    // 1000 * 33 / 100 = 330
    assert_eq!(v.claim(), 330);
    assert_eq!(token.balance(&b), 330);
    env.ledger().set_sequence_number(44);
    assert_eq!(v.claim(), 10);
}

#[test]
fn everything_vests_at_the_end() {
    let (env, v, token, b) = setup();
    env.ledger().set_sequence_number(200);
    assert_eq!(v.claim(), 1_000);
    assert_eq!(token.balance(&b), 1_000);
    assert_eq!(token.balance(&v.address), 0);
    assert_eq!(v.try_claim(), Err(Ok(VestingError::NothingToClaim.into())));
}

#[test]
fn rounds_down() {
    let s = Schedule {
        total: 10,
        start: 0,
        cliff: 0,
        end: 3,
    };
    assert_eq!(s.vested_at(1), 3);
    assert_eq!(s.vested_at(2), 6);
    assert_eq!(s.vested_at(3), 10);
}
