//! The escrow suite against the reference escrow (must pass) and a broken
//! escrow that pays a deal twice (must fail).

use invarium::{explore, run, Outcome};
use invarium_escrow::{random_action, Action::*, Escrow, EscrowTarget};
use soroban_sdk::{Address, Env};

macro_rules! target {
    ($name:ident, $contract:path, $client:path) => {
        struct $name;

        impl EscrowTarget for $name {
            fn deploy(env: &Env, token: &Address) -> Address {
                env.register($contract, (token.clone(),))
            }

            fn deposit(
                env: &Env,
                escrow: &Address,
                depositor: &Address,
                beneficiary: &Address,
                amount: i128,
                deadline: u32,
            ) -> Result<u32, String> {
                <$client>::new(env, escrow)
                    .try_deposit(depositor, beneficiary, &amount, &deadline)
                    .map(|r| r.unwrap())
                    .map_err(|e| format!("{e:?}"))
            }

            fn release(env: &Env, escrow: &Address, id: u32) -> Result<(), String> {
                <$client>::new(env, escrow)
                    .try_release(&id)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}"))
            }

            fn refund(env: &Env, escrow: &Address, id: u32) -> Result<(), String> {
                <$client>::new(env, escrow)
                    .try_refund(&id)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}"))
            }
        }
    };
}

target!(
    Reference,
    invarium_example_escrow::Escrow,
    invarium_example_escrow::EscrowClient
);
target!(
    DoubleRelease,
    invarium_broken_double_release_escrow::DoubleReleaseEscrow,
    invarium_broken_double_release_escrow::DoubleReleaseEscrowClient
);

fn two_deals_released_twice() -> Vec<invarium_escrow::Action> {
    vec![
        Deposit {
            from: 0,
            to: 1,
            amount: 300,
            lasts: 10,
        },
        Deposit {
            from: 2,
            to: 3,
            amount: 400,
            lasts: 10,
        },
        Release { deal: 0 },
        Release { deal: 0 },
        Refund { deal: 1 },
        AdvanceLedger(11),
        Refund { deal: 1 },
        Deposit {
            from: 3,
            to: 0,
            amount: 5_000,
            lasts: 1,
        },
        Deposit {
            from: 3,
            to: 0,
            amount: 0,
            lasts: 1,
        },
        Release { deal: 9 },
    ]
}

#[test]
fn reference_escrow_holds_every_invariant() {
    let trace =
        run::<Escrow<Reference>>(&two_deals_released_twice()).unwrap_or_else(|f| panic!("{f}"));
    let rejected: Vec<_> = trace
        .steps
        .iter()
        .filter(|s| matches!(s.outcome, Outcome::Rejected(_)))
        .map(|s| s.description.as_str())
        .collect();
    assert_eq!(
        rejected,
        [
            "release deal #1",
            "refund deal #2",
            "dave deposits 5000 for alice, deadline in 1 ledgers",
            "dave deposits 0 for alice, deadline in 1 ledgers",
            "release deal #2",
        ]
    );
}

#[test]
fn double_release_is_caught() {
    let failure = run::<Escrow<DoubleRelease>>(&two_deals_released_twice())
        .expect_err("paying a deal twice must fail");
    assert_eq!(failure.violation.invariant, "escrow-conserved");
    assert_eq!(failure.violation.expected.as_deref(), Some("400"));
    assert_eq!(failure.violation.actual.as_deref(), Some("100"));
    assert_eq!(failure.steps.len(), 4, "caught on the second release");
}

#[test]
fn reference_escrow_survives_random_sequences() {
    if let Err(cx) = explore::<Escrow<Reference>, _>(1, 64, 24, random_action) {
        panic!("{}", cx.failure);
    }
}

#[test]
fn random_sequences_find_the_double_release() {
    let cx = explore::<Escrow<DoubleRelease>, _>(1, 128, 24, random_action)
        .expect_err("the bug should be found");
    assert!(cx.actions.len() <= 4, "{}", cx.failure);
}
