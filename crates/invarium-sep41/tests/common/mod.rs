//! Sep41Target impls for the example token and the broken tokens.

#![allow(dead_code)]

use invarium_sep41::Sep41Target;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn ctor_args(env: &Env) -> (Address, u32, String, String) {
    (
        Address::generate(env),
        7u32,
        String::from_str(env, "Test"),
        String::from_str(env, "TST"),
    )
}

macro_rules! target {
    ($name:ident, $contract:path, $client:path) => {
        pub struct $name;

        impl Sep41Target for $name {
            fn deploy(env: &Env) -> Address {
                env.register($contract, ctor_args(env))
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
    Example,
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
target!(
    AdditiveApprove,
    invarium_broken_additive_approve_token::AdditiveApproveToken,
    invarium_broken_additive_approve_token::AdditiveApproveTokenClient
);
