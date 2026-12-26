//! The escrow invariants.

use invarium::{Invariant, Violation};
use soroban_sdk::{token::TokenClient, Env};

use crate::Model;

pub fn all() -> Vec<Box<dyn Invariant<Model>>> {
    vec![Box::new(EscrowConserved), Box::new(PayoutsMatch)]
}

/// The escrow holds exactly what was deposited minus what was released
/// and refunded. Less means money left twice or went to the wrong place;
/// more means a payout never happened.
pub struct EscrowConserved;

impl Invariant<Model> for EscrowConserved {
    fn name(&self) -> &'static str {
        "escrow-conserved"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let held = TokenClient::new(env, &model.token).balance(&model.escrow);
        if held == model.held {
            Ok(())
        } else {
            Err(Violation::new(
                self.name(),
                "the escrow's token balance is not deposited minus released minus refunded",
            )
            .values(model.held, held))
        }
    }
}

/// Every account holds what a correct escrow would have left it: deposits
/// taken once, each payout received once, by the right party.
pub struct PayoutsMatch;

impl Invariant<Model> for PayoutsMatch {
    fn name(&self) -> &'static str {
        "payouts-match"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let token = TokenClient::new(env, &model.token);
        for (i, address) in model.actors.iter().enumerate() {
            let actual = token.balance(address);
            if actual != model.balances[i] {
                return Err(Violation::new(
                    self.name(),
                    format!(
                        "{}'s token balance does not match the model",
                        model.actors.name(i as u8)
                    ),
                )
                .values(model.balances[i], actual));
            }
        }
        Ok(())
    }
}
