//! The SEP-41 invariants.

use invarium::{Invariant, Violation};
use soroban_sdk::{token::TokenClient, Env};

use crate::Model;

/// Every invariant in the suite, in the order they are checked.
pub fn all() -> Vec<Box<dyn Invariant<Model>>> {
    vec![
        Box::new(SupplyConserved),
        Box::new(BalancesMatch),
        Box::new(AllowancesMatch),
    ]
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

/// Every allowance reads as a correct token would report it: set by
/// `approve` (which replaces, never adds), lowered by exactly the amount
/// `transfer_from` and `burn_from` spend, and zero once it has expired.
pub struct AllowancesMatch;

impl Invariant<Model> for AllowancesMatch {
    fn name(&self) -> &'static str {
        "allowances-match"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let client = TokenClient::new(env, &model.token);
        let n = model.actors.len();
        for from in 0..n {
            for spender in 0..n {
                let expected = model.allowance(from, spender);
                let actual = client.allowance(
                    model.actors.get(from as u8),
                    model.actors.get(spender as u8),
                );
                if actual != expected {
                    let (f, s) = (
                        model.actors.name(from as u8),
                        model.actors.name(spender as u8),
                    );
                    return Err(Violation::new(
                        self.name(),
                        format!(
                            "{s}'s allowance on {f}'s balance does not match the model \
                             (ledger {})",
                            model.ledger
                        ),
                    )
                    .values(expected, actual));
                }
            }
        }
        Ok(())
    }
}
