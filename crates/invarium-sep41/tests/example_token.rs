//! The SEP-41 suite against the example token (must pass) and a broken
//! token (must fail).

use invarium::{run, Outcome};
use invarium_sep41::{Action, Sep41, Sep41Target};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

use invarium_broken_extra_credit_token::{ExtraCreditToken, ExtraCreditTokenClient};
use invarium_example_token::{Token, TokenClient};

fn ctor_args(env: &Env, admin: Address) -> (Address, u32, String, String) {
    (
        admin,
        7u32,
        String::from_str(env, "Test"),
        String::from_str(env, "TST"),
    )
}

struct Example;

impl Sep41Target for Example {
    fn deploy(env: &Env) -> Address {
        let admin = Address::generate(env);
        env.register(Token, ctor_args(env, admin))
    }

    fn mint(
        env: &Env,
        token: &Address,
        to: &Address,
        amount: i128,
    ) -> Result<(), std::string::String> {
        TokenClient::new(env, token)
            .try_mint(to, &amount)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}

struct ExtraCredit;

impl Sep41Target for ExtraCredit {
    fn deploy(env: &Env) -> Address {
        let admin = Address::generate(env);
        env.register(ExtraCreditToken, ctor_args(env, admin))
    }

    fn mint(
        env: &Env,
        token: &Address,
        to: &Address,
        amount: i128,
    ) -> Result<(), std::string::String> {
        ExtraCreditTokenClient::new(env, token)
            .try_mint(to, &amount)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}

/// A sequence that touches every action, including rejected calls,
/// self-transfers, expiry and a past-dated approve.
fn everyday_sequence() -> Vec<Action> {
    use Action::*;
    vec![
        Mint {
            to: 0,
            amount: 1_000,
        },
        Mint { to: 1, amount: 50 },
        Mint { to: 2, amount: -5 },
        Transfer {
            from: 0,
            to: 1,
            amount: 300,
        },
        Transfer {
            from: 1,
            to: 1,
            amount: 350,
        },
        Transfer {
            from: 2,
            to: 0,
            amount: 1,
        },
        Transfer {
            from: 0,
            to: 2,
            amount: -10,
        },
        Approve {
            from: 0,
            spender: 3,
            amount: 200,
            live_for: 10,
        },
        TransferFrom {
            spender: 3,
            from: 0,
            to: 2,
            amount: 120,
        },
        TransferFrom {
            spender: 3,
            from: 0,
            to: 2,
            amount: 81,
        },
        Approve {
            from: 0,
            spender: 3,
            amount: 50,
            live_for: 10,
        },
        BurnFrom {
            spender: 3,
            from: 0,
            amount: 20,
        },
        AdvanceLedger(11),
        TransferFrom {
            spender: 3,
            from: 0,
            to: 2,
            amount: 1,
        },
        Approve {
            from: 1,
            spender: 2,
            amount: 10,
            live_for: -1,
        },
        Approve {
            from: 1,
            spender: 2,
            amount: 0,
            live_for: -1,
        },
        Burn {
            from: 1,
            amount: 100,
        },
        Burn {
            from: 2,
            amount: 1_000,
        },
        Transfer {
            from: 0,
            to: 3,
            amount: 0,
        },
    ]
}

#[test]
fn example_token_holds_every_invariant() {
    let trace =
        run::<Sep41<Example>>(&everyday_sequence()).unwrap_or_else(|failure| panic!("{failure}"));

    let rejected: Vec<_> = trace
        .steps
        .iter()
        .filter(|s| matches!(s.outcome, Outcome::Rejected(_)))
        .map(|s| s.description.as_str())
        .collect();
    // The calls a correct token must refuse.
    assert_eq!(
        rejected,
        [
            "mint -5 to carol",
            "transfer 1 from carol to alice",
            "transfer -10 from alice to carol",
            "dave moves 81 from alice to carol using an allowance",
            "dave moves 1 from alice to carol using an allowance",
            "bob approves carol for 10, live for -1 ledgers",
            "burn 1000 from carol",
        ]
    );
}

#[test]
fn extra_credit_token_is_caught_by_supply_conserved() {
    let failure = run::<Sep41<ExtraCredit>>(&everyday_sequence())
        .expect_err("a token that creates value on transfer must fail");

    assert_eq!(failure.violation.invariant, "supply-conserved");
    assert_eq!(failure.violation.expected.as_deref(), Some("1050"));
    assert_eq!(failure.violation.actual.as_deref(), Some("1051"));
    // Caught on the first transfer, not later.
    assert_eq!(
        failure.steps.last().unwrap().description,
        "transfer 300 from alice to bob"
    );

    let report = failure.to_string();
    assert!(
        report.contains("  4. transfer 300 from alice to bob"),
        "{report}"
    );
}
