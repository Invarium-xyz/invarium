//! The vesting suite against the reference contract (must pass) and a
//! contract that rounds vested amounts up (must fail).

use invarium::{explore, run, Outcome};
use invarium_vesting::{random_action, Action::*, Schedule, Vesting, VestingTarget};
use soroban_sdk::{Address, Env};

macro_rules! target {
    ($name:ident, $krate:ident, $contract:ident, $client:ident) => {
        struct $name;

        impl VestingTarget for $name {
            fn deploy(env: &Env, token: &Address, beneficiary: &Address, s: Schedule) -> Address {
                let schedule = $krate::Schedule {
                    total: s.total,
                    start: s.start,
                    cliff: s.cliff,
                    end: s.end,
                };
                env.register(
                    $krate::$contract,
                    (token.clone(), beneficiary.clone(), schedule),
                )
            }

            fn claim(env: &Env, vesting: &Address) -> Result<(), String> {
                $krate::$client::new(env, vesting)
                    .try_claim()
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}"))
            }
        }
    };
}

target!(Reference, invarium_example_vesting, Vesting, VestingClient);
target!(
    RoundUp,
    invarium_broken_round_up_vesting,
    RoundUpVesting,
    RoundUpVestingClient
);

fn across_the_schedule() -> Vec<invarium_vesting::Action> {
    vec![
        Claim,             // ledger 0, before start: nothing due
        AdvanceLedger(39), // 39: one ledger before the cliff
        Claim,
        AdvanceLedger(1), // 40: the cliff, 30% vested
        Claim,
        Claim,            // nothing new
        AdvanceLedger(3), // 43
        Claim,
        AdvanceLedger(100), // 143: past the end
        Claim,
        Claim,
    ]
}

#[test]
fn reference_vesting_holds_every_invariant() {
    let trace = run::<Vesting<Reference>>(&across_the_schedule()).unwrap_or_else(|f| panic!("{f}"));
    let accepted: Vec<_> = trace
        .steps
        .iter()
        .filter(|s| s.outcome == Outcome::Ok && s.description.contains("claims"))
        .map(|s| s.description.as_str())
        .collect();
    assert_eq!(
        accepted,
        [
            "alice claims at ledger 40 (vested 3002)",
            "alice claims at ledger 43 (vested 3302)",
            "alice claims at ledger 143 (vested 10007)",
        ]
    );
}

#[test]
fn rounding_up_is_caught() {
    let failure =
        run::<Vesting<RoundUp>>(&across_the_schedule()).expect_err("rounding up must fail");
    assert_eq!(failure.violation.invariant, "claimed-within-vested");
    assert_eq!(failure.violation.expected.as_deref(), Some("at most 3002"));
    assert_eq!(failure.violation.actual.as_deref(), Some("3003"));
}

#[test]
fn reference_vesting_survives_random_sequences() {
    if let Err(cx) = explore::<Vesting<Reference>, _>(1, 64, 32, random_action) {
        panic!("{}", cx.failure);
    }
}

#[test]
fn random_sequences_find_the_rounding() {
    let cx = explore::<Vesting<RoundUp>, _>(1, 64, 32, random_action)
        .expect_err("the bug should be found");
    assert_eq!(cx.failure.violation.invariant, "claimed-within-vested");
    // A few ledger advances to pass the cliff (each is at most 15), then
    // one claim. Shrinking removes steps but doesn't merge them.
    assert!(cx.actions.len() <= 5, "{}", cx.failure);
    assert_eq!(cx.actions.last(), Some(&Claim));
}
