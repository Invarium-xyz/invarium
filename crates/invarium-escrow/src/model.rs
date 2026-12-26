use invarium::Actors;
use soroban_sdk::Address;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DealStatus {
    Open,
    Released,
    Refunded,
}

/// A deal as a correct escrow would record it.
#[derive(Clone, Debug)]
pub struct DealModel {
    /// The id the contract returned, if it accepted the deposit.
    pub contract_id: Option<u32>,
    pub depositor: usize,
    pub beneficiary: usize,
    pub amount: i128,
    pub deadline: u32,
    pub status: DealStatus,
}

/// What a correct escrow and its token hold after the actions so far.
#[derive(Clone, Debug)]
pub struct Model {
    pub escrow: Address,
    pub token: Address,
    pub actors: Actors,
    /// Expected token balance of each actor.
    pub balances: Vec<i128>,
    pub deals: Vec<DealModel>,
    /// Deposited minus released minus refunded.
    pub held: i128,
    pub ledger: u32,
}

impl Model {
    pub fn idx(&self, i: u8) -> usize {
        i as usize % self.actors.len()
    }

    /// Records a deposit if a correct escrow accepts it.
    pub fn deposit(&mut self, from: usize, to: usize, amount: i128, deadline: u32) -> bool {
        if amount <= 0 || self.balances[from] < amount {
            return false;
        }
        self.balances[from] -= amount;
        self.held += amount;
        self.deals.push(DealModel {
            contract_id: None,
            depositor: from,
            beneficiary: to,
            amount,
            deadline,
            status: DealStatus::Open,
        });
        true
    }

    /// Index into `deals` that an action's `deal` byte points at.
    pub fn deal_index(&self, deal: u8) -> Option<usize> {
        if self.deals.is_empty() {
            None
        } else {
            Some(deal as usize % self.deals.len())
        }
    }

    pub fn release(&mut self, index: Option<usize>) -> bool {
        let Some(i) = index else { return false };
        let d = &mut self.deals[i];
        if d.status != DealStatus::Open || d.contract_id.is_none() {
            return false;
        }
        d.status = DealStatus::Released;
        let (to, amount) = (d.beneficiary, d.amount);
        self.balances[to] += amount;
        self.held -= amount;
        true
    }

    pub fn refund(&mut self, index: Option<usize>) -> bool {
        let Some(i) = index else { return false };
        let ledger = self.ledger;
        let d = &mut self.deals[i];
        if d.status != DealStatus::Open || d.contract_id.is_none() || ledger <= d.deadline {
            return false;
        }
        d.status = DealStatus::Refunded;
        let (to, amount) = (d.depositor, d.amount);
        self.balances[to] += amount;
        self.held -= amount;
        true
    }
}
