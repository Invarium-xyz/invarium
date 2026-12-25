use core::marker::PhantomData;

use invarium::{explore, Counterexample, Rng};

use crate::{Action, Sep41, Sep41Target, ACTORS};

/// Seed used when `INVARIUM_SEED` is not set. Fixed, so CI runs are
/// repeatable; set `INVARIUM_SEED` to explore other sequences.
pub const DEFAULT_SEED: u64 = 41;

/// Random-sequence check of a SEP-41 token. Build one with [`check`].
pub struct Check<T> {
    cases: u32,
    steps: usize,
    seed: u64,
    _target: PhantomData<T>,
}

/// Starts a random-sequence check of token `T` with 256 cases of up to 32
/// steps each.
///
/// ```ignore
/// invarium_sep41::check::<MyToken>().cases(500).run();
/// ```
pub fn check<T: Sep41Target>() -> Check<T> {
    let seed = std::env::var("INVARIUM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_SEED);
    Check {
        cases: 256,
        steps: 32,
        seed,
        _target: PhantomData,
    }
}

impl<T: Sep41Target> Check<T> {
    /// How many random sequences to run.
    pub fn cases(mut self, cases: u32) -> Self {
        self.cases = cases;
        self
    }

    /// The longest sequence to generate.
    pub fn steps(mut self, steps: usize) -> Self {
        self.steps = steps;
        self
    }

    /// Fixes the seed, overriding `INVARIUM_SEED`.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Runs the check and returns the shrunk counterexample on failure.
    pub fn try_run(self) -> Result<(), Box<Counterexample<Action>>> {
        explore::<Sep41<T>, _>(self.seed, self.cases, self.steps, random_action)
    }

    /// Runs the check and panics with a readable report on failure.
    pub fn run(self) {
        if let Err(cx) = self.try_run() {
            panic!(
                "{}\nfound in case {} (replay with INVARIUM_SEED={}), shrunk to {} step(s)",
                cx.failure,
                cx.case,
                cx.seed,
                cx.actions.len()
            );
        }
    }
}

/// One random SEP-41 action. Amounts stay small so balances and
/// allowances collide often; a few are negative to test rejection.
pub fn random_action(rng: &mut Rng) -> Action {
    let who = |rng: &mut Rng| rng.below(ACTORS as u64) as u8;
    let amount = |rng: &mut Rng| {
        if rng.chance(5) {
            rng.range_i128(-10, -1)
        } else if rng.chance(10) {
            0
        } else {
            rng.range_i128(1, 500)
        }
    };
    match rng.below(100) {
        0..=19 => Action::Mint {
            to: who(rng),
            amount: amount(rng),
        },
        20..=44 => Action::Transfer {
            from: who(rng),
            to: who(rng),
            amount: amount(rng),
        },
        45..=59 => Action::Approve {
            from: who(rng),
            spender: who(rng),
            amount: amount(rng),
            live_for: rng.range_i128(-5, 20) as i32,
        },
        60..=74 => Action::TransferFrom {
            spender: who(rng),
            from: who(rng),
            to: who(rng),
            amount: amount(rng),
        },
        75..=82 => Action::Burn {
            from: who(rng),
            amount: amount(rng),
        },
        83..=89 => Action::BurnFrom {
            spender: who(rng),
            from: who(rng),
            amount: amount(rng),
        },
        _ => Action::AdvanceLedger(rng.below(16) as u32),
    }
}
