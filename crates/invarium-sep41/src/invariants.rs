//! The SEP-41 invariants.

use invarium::{Invariant, Violation};
use soroban_sdk::{token::TokenClient, Env};

use crate::Model;

/// Every invariant in the suite, in the order they are checked.
pub fn all() -> Vec<Box<dyn Invariant<Model>>> {
    vec![Box::new(SupplyConserved), Box::new(BalancesMatch)]
}

/// The balances of all accounts add up to everything minted minus
/// everything burned. Transfers move tokens; they never create or destroy
/// them.
pub struct SupplyConserved;

impl Invariant<Model> for SupplyConserved {
    fn name(&self) -> &'static str {
        "supply-conserved"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let client = TokenClient::new(env, &model.token);
        let total: i128 = model.actors.iter().map(|a| client.balance(a)).sum();
        if total == model.supply {
            Ok(())
        } else {
            Err(Violation::new(
                self.name(),
                "the sum of all balances is not minted minus burned",
            )
            .values(model.supply, total))
        }
    }
}

/// Each account's balance is exactly what a correct token would hold.
pub struct BalancesMatch;

impl Invariant<Model> for BalancesMatch {
    fn name(&self) -> &'static str {
        "balances-match"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let client = TokenClient::new(env, &model.token);
        for (i, address) in model.actors.iter().enumerate() {
            let actual = client.balance(address);
            let expected = model.balances[i];
            if actual != expected {
                let who = model.actors.name(i as u8);
                return Err(Violation::new(
                    self.name(),
                    format!("{who}'s balance does not match the model"),
                )
                .values(expected, actual));
            }
        }
        Ok(())
    }
}
