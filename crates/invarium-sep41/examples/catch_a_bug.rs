//! A two-minute demo: run the SEP-41 suite on a correct token, then on two
//! deliberately broken ones, and print what Invarium reports.
//!
//!     cargo run -p invarium-sep41 --example catch_a_bug

use invarium_sep41::{check, Sep41Target};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn ctor(env: &Env) -> (Address, u32, String, String) {
    (
        Address::generate(env),
        7u32,
        String::from_str(env, "Demo"),
        String::from_str(env, "DEMO"),
    )
}

macro_rules! target {
    ($name:ident, $contract:path, $client:path) => {
        struct $name;
        impl Sep41Target for $name {
            fn deploy(env: &Env) -> Address {
                env.register($contract, ctor(env))
            }
            fn mint(
                env: &Env,
                token: &Address,
                to: &Address,
                amount: i128,
            ) -> Result<(), std::string::String> {
                <$client>::new(env, token)
                    .try_mint(to, &amount)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}"))
            }
        }
    };
}

target!(
    Correct,
    invarium_example_token::Token,
    invarium_example_token::TokenClient
);
target!(
    ExtraCredit,
    invarium_broken_extra_credit_token::ExtraCreditToken,
    invarium_broken_extra_credit_token::ExtraCreditTokenClient
);
target!(
    NoExpiry,
    invarium_broken_no_expiry_token::NoExpiryToken,
    invarium_broken_no_expiry_token::NoExpiryTokenClient
);

fn main() {
    println!("1. The example token, 256 random sequences of up to 32 steps:");
    match check::<Correct>().seed(1).try_run() {
        Ok(()) => println!("   every invariant held\n"),
        Err(cx) => println!("{}", cx.failure),
    }

    println!("2. A token that credits one extra unit on every transfer:");
    if let Err(cx) = check::<ExtraCredit>().seed(1).try_run() {
        println!("{}", indent(&cx.failure.to_string()));
    }

    println!("3. A token whose allowances never expire:");
    if let Err(cx) = check::<NoExpiry>().seed(1).try_run() {
        println!("{}", indent(&cx.failure.to_string()));
    }
}

fn indent(s: &str) -> std::string::String {
    s.lines().map(|l| format!("   {l}\n")).collect()
}
