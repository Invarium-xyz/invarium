//! Random action sequences and shrinking, with no extra dependencies.
//!
//! [`Rng`] is a small deterministic generator (SplitMix64), so a failing
//! run can be replayed from its seed. [`explore`] runs many random
//! sequences against a scenario and, on the first failure, [`shrink`]s the
//! sequence to a short one that still breaks the same invariant.

use crate::{run, Failure, Scenario};

/// Deterministic pseudo-random numbers (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. `n` must be greater than 0.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "Rng::below needs n > 0");
        self.next_u64() % n
    }

    /// A number in `lo..=hi`.
    pub fn range_i128(&mut self, lo: i128, hi: i128) -> i128 {
        assert!(lo <= hi, "Rng::range_i128 needs lo <= hi");
        let span = (hi - lo) as u128 + 1;
        lo + (self.next_u64() as u128 % span) as i128
    }

    /// True with probability `percent` / 100.
    pub fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    pub fn byte(&mut self) -> u8 {
        self.next_u64() as u8
    }
}

/// A failing random run after shrinking.
#[derive(Debug)]
pub struct Counterexample<A> {
    /// Seed of the case that failed first; replays the original sequence.
    pub seed: u64,
    /// Which case (0-based) failed.
    pub case: u32,
    /// The shortest sequence found that still breaks the same invariant.
    pub actions: Vec<A>,
    /// The failure for `actions`.
    pub failure: Failure,
}

/// Runs `cases` random sequences of up to `max_steps` actions each.
///
/// Case `i` uses the seed `seed + i`, so any failing case can be replayed
/// alone. Returns the first failure, shrunk.
pub fn explore<S, G>(
    seed: u64,
    cases: u32,
    max_steps: usize,
    mut generate: G,
) -> Result<(), Box<Counterexample<S::Action>>>
where
    S: Scenario,
    G: FnMut(&mut Rng) -> S::Action,
{
    for case in 0..cases {
        let case_seed = seed.wrapping_add(case as u64);
        let mut rng = Rng::new(case_seed);
        let len = 1 + rng.below(max_steps.max(1) as u64) as usize;
        let actions: Vec<S::Action> = (0..len).map(|_| generate(&mut rng)).collect();

        if let Err(failure) = run::<S>(&actions) {
            let (actions, failure) = shrink::<S>(actions, failure);
            return Err(Box::new(Counterexample {
                seed: case_seed,
                case,
                actions,
                failure,
            }));
        }
    }
    Ok(())
}

/// Removes actions from a failing sequence while it keeps breaking the same
/// invariant, first in large chunks, then one at a time.
pub fn shrink<S: Scenario>(
    mut actions: Vec<S::Action>,
    mut failure: Failure,
) -> (Vec<S::Action>, Failure) {
    // Everything after the failing step is irrelevant.
    actions.truncate(failure.steps.len());
    let target = failure.violation.invariant;

    let mut chunk = actions.len() / 2;
    while chunk >= 1 {
        let mut start = 0;
        while start < actions.len() {
            let end = (start + chunk).min(actions.len());
            let mut candidate = actions.clone();
            candidate.drain(start..end);
            match run::<S>(&candidate) {
                Err(f) if f.violation.invariant == target => {
                    candidate.truncate(f.steps.len());
                    actions = candidate;
                    failure = f;
                    // Retry the same position: the next chunk slid into it.
                }
                _ => start += chunk,
            }
        }
        chunk /= 2;
    }
    (actions, failure)
}
