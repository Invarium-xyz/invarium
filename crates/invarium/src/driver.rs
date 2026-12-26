use core::fmt;
use soroban_sdk::{testutils::EnvTestConfig, Env};

use crate::{Invariant, Violation};

/// What happened when the scenario applied one action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The contract accepted the call.
    Ok,
    /// The contract rejected the call. Rejections are often correct (for
    /// example a transfer larger than the balance); invariants decide whether
    /// a rejection left the state as it should be.
    Rejected(String),
}

/// A contract under test plus the shadow model Invarium keeps for it.
pub trait Scenario: Sized {
    /// One step a random test can take, e.g. `Transfer { from, to, amount }`.
    type Action: fmt::Debug + Clone;
    /// The expected state of the contract.
    type Model;

    /// Registers the contract in `env` and builds the starting model.
    fn setup(env: &Env) -> Self;

    /// Calls the contract for `action` and updates the model to match what
    /// a correct contract would have done.
    fn apply(&mut self, env: &Env, action: &Self::Action) -> Outcome;

    /// The current shadow model.
    fn model(&self) -> &Self::Model;

    /// The invariants to check after every action.
    fn invariants(&self) -> Vec<Box<dyn Invariant<Self::Model>>>;

    /// Describes an action for reports. Override to show readable account
    /// names instead of indexes.
    fn describe(&self, action: &Self::Action) -> String {
        format!("{action:?}")
    }
}

/// One applied action and its outcome.
#[derive(Clone, Debug)]
pub struct Step {
    pub description: String,
    pub outcome: Outcome,
}

/// Every step of a run that broke no invariant.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub steps: Vec<Step>,
}

/// A run that broke an invariant: the steps up to and including the one
/// after which the check failed.
#[derive(Clone, Debug)]
pub struct Failure {
    pub steps: Vec<Step>,
    pub violation: Violation,
}

/// Runs `actions` against a fresh scenario, checking every invariant after
/// setup and after each action.
///
/// The environment mocks all auths, so the sequence explores accounting, not
/// signatures. Authorization rules get their own invariants.
pub fn run<S: Scenario>(actions: &[S::Action]) -> Result<Trace, Failure> {
    // Random runs create thousands of environments; writing a ledger
    // snapshot file for each one would dominate the run time.
    let env = Env::new_with_config(EnvTestConfig {
        capture_snapshot_at_drop: false,
    });
    env.mock_all_auths();

    let mut scenario = S::setup(&env);
    let invariants = scenario.invariants();
    let mut steps = Vec::with_capacity(actions.len());

    check_all(&env, &scenario, &invariants, &steps)?;

    for action in actions {
        let description = scenario.describe(action);
        let outcome = scenario.apply(&env, action);
        steps.push(Step {
            description,
            outcome,
        });
        check_all(&env, &scenario, &invariants, &steps)?;
    }

    Ok(Trace { steps })
}

fn check_all<S: Scenario>(
    env: &Env,
    scenario: &S,
    invariants: &[Box<dyn Invariant<S::Model>>],
    steps: &[Step],
) -> Result<(), Failure> {
    for invariant in invariants {
        if let Err(violation) = invariant.check(env, scenario.model()) {
            return Err(Failure {
                steps: steps.to_vec(),
                violation,
            });
        }
    }
    Ok(())
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "invariant broken: {}", self.violation)?;
        if self.steps.is_empty() {
            return writeln!(f, "  (right after setup, before any action)");
        }
        for (i, step) in self.steps.iter().enumerate() {
            match &step.outcome {
                Outcome::Ok => writeln!(f, "  {:>3}. {}", i + 1, step.description)?,
                Outcome::Rejected(why) => writeln!(
                    f,
                    "  {:>3}. {} -> rejected: {}",
                    i + 1,
                    step.description,
                    why
                )?,
            }
        }
        Ok(())
    }
}

impl std::error::Error for Failure {}
