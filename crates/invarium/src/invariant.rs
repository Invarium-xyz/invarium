use core::fmt;
use soroban_sdk::Env;

/// A rule that must hold after every action in a scenario.
///
/// `M` is the scenario's shadow model: the state Invarium expects the
/// contract to be in. An invariant usually reads the real contract through
/// `env` and compares it with the model.
pub trait Invariant<M> {
    /// Short, stable name shown in failure reports, e.g. `supply-conserved`.
    fn name(&self) -> &'static str;

    /// Returns `Err` with a description a contract author can act on when
    /// the rule is broken.
    fn check(&self, env: &Env, model: &M) -> Result<(), Violation>;
}

/// A broken invariant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// Name of the invariant that failed.
    pub invariant: &'static str,
    /// What went wrong, in plain words.
    pub message: String,
    /// The value the model expected, if the rule compares values.
    pub expected: Option<String>,
    /// The value the contract actually had.
    pub actual: Option<String>,
}

impl Violation {
    pub fn new(invariant: &'static str, message: impl Into<String>) -> Self {
        Self {
            invariant,
            message: message.into(),
            expected: None,
            actual: None,
        }
    }

    /// Adds an expected/actual pair to the violation.
    pub fn values(mut self, expected: impl fmt::Display, actual: impl fmt::Display) -> Self {
        self.expected = Some(expected.to_string());
        self.actual = Some(actual.to_string());
        self
    }

    /// Helper for the common "these two numbers should match" check.
    pub fn check_eq<T>(
        invariant: &'static str,
        what: &str,
        expected: T,
        actual: T,
    ) -> Result<(), Violation>
    where
        T: PartialEq + fmt::Display,
    {
        if expected == actual {
            Ok(())
        } else {
            Err(
                Violation::new(invariant, format!("{what} does not match the model"))
                    .values(expected, actual),
            )
        }
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.invariant, self.message)?;
        if let (Some(e), Some(a)) = (&self.expected, &self.actual) {
            write!(f, " (expected {e}, got {a})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Violation {}
