use soroban_sdk::{testutils::Address as _, Address, Env};

const NAMES: [&str; 8] = [
    "alice", "bob", "carol", "dave", "erin", "frank", "grace", "heidi",
];

/// A small, fixed cast of test accounts with readable names.
///
/// Random actions pick accounts by index (`actors.get(i)`), and the index is
/// wrapped, so any `u8` from a generator maps to a valid account. Keeping the
/// cast small makes collisions (self-transfers, re-approvals) common, which
/// is where accounting bugs hide.
#[derive(Clone, Debug)]
pub struct Actors {
    addresses: Vec<Address>,
}

impl Actors {
    /// Generates `count` accounts (1 to 8).
    pub fn generate(env: &Env, count: usize) -> Self {
        assert!(
            (1..=NAMES.len()).contains(&count),
            "Actors::generate supports 1 to {} accounts",
            NAMES.len()
        );
        let addresses = (0..count).map(|_| Address::generate(env)).collect();
        Self { addresses }
    }

    pub fn len(&self) -> usize {
        self.addresses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.addresses.is_empty()
    }

    /// The account at `index`, wrapping around the cast.
    pub fn get(&self, index: u8) -> &Address {
        &self.addresses[index as usize % self.addresses.len()]
    }

    /// The readable name for `index`, wrapping like [`Actors::get`].
    pub fn name(&self, index: u8) -> &'static str {
        NAMES[index as usize % self.addresses.len()]
    }

    /// The readable name of an address, if it belongs to the cast.
    pub fn name_of(&self, address: &Address) -> Option<&'static str> {
        self.addresses
            .iter()
            .position(|a| a == address)
            .map(|i| NAMES[i])
    }

    pub fn iter(&self) -> impl Iterator<Item = &Address> {
        self.addresses.iter()
    }
}
