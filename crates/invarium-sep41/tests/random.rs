//! Random sequences: the example token must survive them, and each broken
//! token must be found and shrunk to a short counterexample.

mod common;

use common::{AdditiveApprove, Example, ExtraCredit, NoExpiry};
use invarium_sep41::check;

#[test]
fn example_token_survives_random_sequences() {
    check::<Example>().cases(64).steps(24).seed(1).run();
}

#[test]
fn random_sequences_find_the_extra_credit_bug() {
    let cx = check::<ExtraCredit>()
        .cases(64)
        .steps(24)
        .seed(1)
        .try_run()
        .expect_err("the bug should be found");
    assert_eq!(cx.failure.violation.invariant, "supply-conserved");
    // A mint and a transfer are enough to show it.
    assert!(cx.actions.len() <= 2, "{}", cx.failure);
}

#[test]
fn random_sequences_find_the_no_expiry_bug() {
    let cx = check::<NoExpiry>()
        .cases(256)
        .steps(32)
        .seed(1)
        .try_run()
        .expect_err("the bug should be found");
    assert_eq!(cx.failure.violation.invariant, "allowances-match");
    assert!(cx.actions.len() <= 3, "{}", cx.failure);
}

#[test]
fn random_sequences_find_the_additive_approve_bug() {
    let cx = check::<AdditiveApprove>()
        .cases(64)
        .steps(24)
        .seed(1)
        .try_run()
        .expect_err("the bug should be found");
    assert_eq!(cx.failure.violation.invariant, "allowances-match");
    assert!(cx.actions.len() <= 2, "{}", cx.failure);
}
