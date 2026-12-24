use std::collections::BTreeMap;

use invarium::Actors;
use soroban_sdk::Address;

/// An allowance as SEP-41 defines it: an amount that stops counting after
/// `live_until_ledger`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowance {
    pub amount: i128,
    pub live_until_ledger: u32,
}

impl Allowance {
    /// The amount that can be spent at `ledger`. An expired allowance counts
    /// as zero.
    pub fn effective(&self, ledger: u32) -> i128 {
        if self.live_until_ledger >= ledger {
            self.amount
        } else {
            0
        }
    }
}

/// What a correct SEP-41 token holds after the actions applied so far.
#[derive(Clone, Debug)]
pub struct Model {
    /// The token contract under test.
    pub token: Address,
    /// The accounts that actions pick from.
    pub actors: Actors,
    /// Expected balance of each actor, by actor index.
    pub balances: Vec<i128>,
    /// Expected allowances, keyed by (owner index, spender index).
    pub allowances: BTreeMap<(usize, usize), Allowance>,
    /// Total minted minus total burned.
    pub supply: i128,
    /// The ledger sequence the model believes the env is at.
    pub ledger: u32,
}

impl Model {
    pub fn new(token: Address, actors: Actors, ledger: u32) -> Self {
        let balances = vec![0; actors.len()];
        Self {
            token,
            actors,
            balances,
            allowances: BTreeMap::new(),
            supply: 0,
            ledger,
        }
    }

    /// Wraps an action's account index into the cast.
    pub fn idx(&self, i: u8) -> usize {
        i as usize % self.actors.len()
    }

    pub fn allowance(&self, from: usize, spender: usize) -> i128 {
        self.allowances
            .get(&(from, spender))
            .map_or(0, |a| a.effective(self.ledger))
    }

    /// Mints `amount` to `to` if a correct token would accept it.
    /// Returns whether the model expects the call to succeed.
    pub fn mint(&mut self, to: usize, amount: i128) -> bool {
        if amount < 0 {
            return false;
        }
        self.balances[to] += amount;
        self.supply += amount;
        true
    }

    pub fn transfer(&mut self, from: usize, to: usize, amount: i128) -> bool {
        if amount < 0 || self.balances[from] < amount {
            return false;
        }
        self.balances[from] -= amount;
        self.balances[to] += amount;
        true
    }

    pub fn approve(&mut self, from: usize, spender: usize, amount: i128, live_until: u32) -> bool {
        if amount < 0 || (amount > 0 && live_until < self.ledger) {
            return false;
        }
        self.allowances.insert(
            (from, spender),
            Allowance {
                amount,
                live_until_ledger: live_until,
            },
        );
        true
    }

    pub fn transfer_from(&mut self, spender: usize, from: usize, to: usize, amount: i128) -> bool {
        if amount < 0 || self.allowance(from, spender) < amount || self.balances[from] < amount {
            return false;
        }
        self.spend_allowance(from, spender, amount);
        self.balances[from] -= amount;
        self.balances[to] += amount;
        true
    }

    pub fn burn(&mut self, from: usize, amount: i128) -> bool {
        if amount < 0 || self.balances[from] < amount {
            return false;
        }
        self.balances[from] -= amount;
        self.supply -= amount;
        true
    }

    pub fn burn_from(&mut self, spender: usize, from: usize, amount: i128) -> bool {
        if amount < 0 || self.allowance(from, spender) < amount || self.balances[from] < amount {
            return false;
        }
        self.spend_allowance(from, spender, amount);
        self.balances[from] -= amount;
        self.supply -= amount;
        true
    }

    fn spend_allowance(&mut self, from: usize, spender: usize, amount: i128) {
        if amount == 0 {
            return;
        }
        if let Some(a) = self.allowances.get_mut(&(from, spender)) {
            a.amount -= amount;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn model() -> Model {
        let env = Env::default();
        let token = Address::generate(&env);
        Model::new(token, Actors::generate(&env, 3), 10)
    }

    #[test]
    fn transfer_rules() {
        let mut m = model();
        assert!(m.mint(0, 100));
        assert!(!m.transfer(0, 1, 101));
        assert!(!m.transfer(0, 1, -1));
        assert!(m.transfer(0, 1, 40));
        assert!(m.transfer(1, 1, 40), "self-transfer of the full balance");
        assert_eq!(m.balances, vec![60, 40, 0]);
        assert_eq!(m.supply, 100);
    }

    #[test]
    fn allowance_expiry_and_overwrite() {
        let mut m = model();
        m.mint(0, 100);
        assert!(m.approve(0, 1, 50, 20));
        assert!(m.approve(0, 1, 30, 20), "approve replaces");
        assert_eq!(m.allowance(0, 1), 30);
        assert!(!m.approve(0, 1, 5, 9), "live_until in the past");
        assert!(m.approve(0, 1, 0, 9), "clearing with a past ledger is fine");
        assert!(m.approve(0, 1, 30, 20));
        m.ledger = 21;
        assert_eq!(m.allowance(0, 1), 0);
        assert!(!m.transfer_from(1, 0, 2, 1));
    }

    #[test]
    fn transfer_from_and_burn_from_spend_allowance() {
        let mut m = model();
        m.mint(0, 100);
        m.approve(0, 1, 50, 20);
        assert!(m.transfer_from(1, 0, 2, 20));
        assert!(m.burn_from(1, 0, 10));
        assert_eq!(m.allowance(0, 1), 20);
        assert_eq!(m.balances, vec![70, 0, 20]);
        assert_eq!(m.supply, 90);
    }
}
