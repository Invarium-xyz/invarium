//! allowances-match must catch tokens that get allowances wrong.

mod common;

use common::{AdditiveApprove, Example, NoExpiry};
use invarium::run;
use invarium_sep41::{Action::*, Sep41};

#[test]
fn spending_an_expired_allowance_is_caught() {
    let seq = [
        Mint { to: 0, amount: 100 },
        Approve {
            from: 0,
            spender: 1,
            amount: 50,
            live_for: 5,
        },
        AdvanceLedger(6),
    ];
    assert!(run::<Sep41<Example>>(&seq).is_ok());

    let failure = run::<Sep41<NoExpiry>>(&seq).expect_err("expiry is ignored");
    assert_eq!(failure.violation.invariant, "allowances-match");
    assert_eq!(failure.violation.expected.as_deref(), Some("0"));
    assert_eq!(failure.violation.actual.as_deref(), Some("50"));
    assert!(
        failure
            .violation
            .message
            .contains("bob's allowance on alice's balance"),
        "{}",
        failure.violation
    );
}

#[test]
fn lowering_an_allowance_that_adds_up_is_caught() {
    let seq = [
        Approve {
            from: 0,
            spender: 1,
            amount: 100,
            live_for: 10,
        },
        Approve {
            from: 0,
            spender: 1,
            amount: 10,
            live_for: 10,
        },
    ];
    assert!(run::<Sep41<Example>>(&seq).is_ok());

    let failure = run::<Sep41<AdditiveApprove>>(&seq).expect_err("approve adds up");
    assert_eq!(failure.violation.invariant, "allowances-match");
    assert_eq!(failure.violation.expected.as_deref(), Some("10"));
    assert_eq!(failure.violation.actual.as_deref(), Some("110"));
    assert_eq!(failure.steps.len(), 2);
}
