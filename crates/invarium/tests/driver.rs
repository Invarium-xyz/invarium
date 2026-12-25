//! Exercises the driver with a pure-Rust "contract" so the core can be tested
//! without compiling a Soroban contract.

use invarium::{run, Invariant, Outcome, Scenario, Violation};
use soroban_sdk::Env;

#[derive(Clone, Debug)]
enum Action {
    Deposit(u32),
    Withdraw(u32),
}

#[derive(Default)]
struct Model {
    expected: i64,
}

/// A piggy bank whose `withdraw` can be made buggy.
struct Bank {
    real: i64,
    buggy: bool,
    model: Model,
}

struct BalanceMatches;

impl Invariant<Model> for BalanceMatches {
    fn name(&self) -> &'static str {
        "balance-matches"
    }
    fn check(&self, _env: &Env, model: &Model) -> Result<(), Violation> {
        // In a real scenario this would read the contract through `env`.
        Violation::check_eq(
            self.name(),
            "balance",
            model.expected,
            REAL.with(|r| *r.borrow()),
        )
    }
}

thread_local! {
    static REAL: std::cell::RefCell<i64> = const { std::cell::RefCell::new(0) };
}

fn bank(buggy: bool) -> Bank {
    REAL.with(|r| *r.borrow_mut() = 0);
    Bank {
        real: 0,
        buggy,
        model: Model::default(),
    }
}

impl Bank {
    fn apply_action(&mut self, action: &Action) -> Outcome {
        let outcome = match *action {
            Action::Deposit(n) => {
                self.real += n as i64;
                self.model.expected += n as i64;
                Outcome::Ok
            }
            Action::Withdraw(n) if (n as i64) > self.model.expected => {
                if self.buggy {
                    // Bug: debits before checking.
                    self.real -= n as i64;
                }
                Outcome::Rejected("insufficient balance".into())
            }
            Action::Withdraw(n) => {
                self.real -= n as i64;
                self.model.expected -= n as i64;
                Outcome::Ok
            }
        };
        REAL.with(|r| *r.borrow_mut() = self.real);
        outcome
    }
}

struct Good(Bank);
struct Buggy(Bank);

impl Scenario for Good {
    type Action = Action;
    type Model = Model;
    fn setup(_env: &Env) -> Self {
        Good(bank(false))
    }
    fn apply(&mut self, _env: &Env, a: &Action) -> Outcome {
        self.0.apply_action(a)
    }
    fn model(&self) -> &Model {
        &self.0.model
    }
    fn invariants(&self) -> Vec<Box<dyn Invariant<Model>>> {
        vec![Box::new(BalanceMatches)]
    }
}

impl Scenario for Buggy {
    type Action = Action;
    type Model = Model;
    fn setup(_env: &Env) -> Self {
        Buggy(bank(true))
    }
    fn apply(&mut self, _env: &Env, a: &Action) -> Outcome {
        self.0.apply_action(a)
    }
    fn model(&self) -> &Model {
        &self.0.model
    }
    fn invariants(&self) -> Vec<Box<dyn Invariant<Model>>> {
        vec![Box::new(BalanceMatches)]
    }
}

const SEQUENCE: &[Action] = &[
    Action::Deposit(10),
    Action::Withdraw(4),
    Action::Withdraw(50),
    Action::Deposit(1),
];

#[test]
fn correct_contract_passes() {
    let trace = run::<Good>(SEQUENCE).expect("no invariant should break");
    assert_eq!(trace.steps.len(), 4);
    assert!(matches!(trace.steps[2].outcome, Outcome::Rejected(_)));
}

#[test]
fn buggy_contract_fails_at_the_right_step() {
    let failure = run::<Buggy>(SEQUENCE).expect_err("the bug should be caught");
    assert_eq!(
        failure.steps.len(),
        3,
        "should stop right after the bad withdraw"
    );
    assert_eq!(failure.violation.invariant, "balance-matches");
    assert_eq!(failure.violation.expected.as_deref(), Some("6"));
    assert_eq!(failure.violation.actual.as_deref(), Some("-44"));
}

#[test]
fn failure_report_lists_numbered_steps() {
    let report = run::<Buggy>(SEQUENCE).unwrap_err().to_string();
    assert!(
        report.starts_with("invariant broken: [balance-matches]"),
        "{report}"
    );
    assert!(
        report.contains("  3. Withdraw(50) -> rejected: insufficient balance"),
        "{report}"
    );
}

#[test]
fn explore_finds_and_shrinks_the_bug() {
    use invarium::{explore, Rng};
    let gen = |rng: &mut Rng| {
        if rng.chance(50) {
            Action::Deposit(rng.below(20) as u32)
        } else {
            Action::Withdraw(rng.below(40) as u32)
        }
    };
    let cx = explore::<Buggy, _>(7, 200, 30, gen).expect_err("random runs should find the bug");
    assert_eq!(cx.failure.violation.invariant, "balance-matches");
    // The smallest failing sequence is one withdraw larger than the balance.
    assert_eq!(cx.actions.len(), 1, "{:?}", cx.actions);
    assert!(matches!(cx.actions[0], Action::Withdraw(n) if n > 0));
}

#[test]
fn explore_passes_a_correct_contract() {
    use invarium::{explore, Rng};
    let gen = |rng: &mut Rng| {
        if rng.chance(50) {
            Action::Deposit(rng.below(20) as u32)
        } else {
            Action::Withdraw(rng.below(40) as u32)
        }
    };
    assert!(explore::<Good, _>(7, 200, 30, gen).is_ok());
}

#[test]
fn rng_is_deterministic() {
    use invarium::Rng;
    let a: Vec<u64> = {
        let mut r = Rng::new(42);
        (0..5).map(|_| r.next_u64()).collect()
    };
    let b: Vec<u64> = {
        let mut r = Rng::new(42);
        (0..5).map(|_| r.next_u64()).collect()
    };
    assert_eq!(a, b);
    let mut r = Rng::new(1);
    for _ in 0..1000 {
        let v = r.range_i128(-10, 10);
        assert!((-10..=10).contains(&v));
    }
}
