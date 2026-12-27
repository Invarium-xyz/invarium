# Writing a new invariant

An invariant is one rule that must hold after every step. This page shows how to add one to an existing suite, and how to build a suite for a pattern Invarium doesn't cover yet.

## Add a rule to an existing suite

Say every SEP-41 balance must stay non-negative. Implement `Invariant` for the suite's model:

```rust
use invarium::{Invariant, Violation};
use invarium_sep41::Model;
use soroban_sdk::{token::TokenClient, Env};

pub struct NoNegativeBalances;

impl Invariant<Model> for NoNegativeBalances {
    fn name(&self) -> &'static str {
        "no-negative-balances"
    }

    fn check(&self, env: &Env, model: &Model) -> Result<(), Violation> {
        let token = TokenClient::new(env, &model.token);
        for (i, who) in model.actors.iter().enumerate() {
            let balance = token.balance(who);
            if balance < 0 {
                return Err(Violation::new(
                    self.name(),
                    format!("{}'s balance is negative", model.actors.name(i as u8)),
                )
                .values("at least 0", balance));
            }
        }
        Ok(())
    }
}
```

To ship it with the suite, add it to `invariants::all()` in `crates/invarium-sep41/src/invariants.rs`.

Guidelines:

- **Read, don't write.** Invariants only read state. Changing state belongs in the scenario.
- **One rule per type.** Give it a short, stable name; people will search for it.
- **Name the account and the values.** "bob's allowance on alice's balance (expected 250, got 400)" saves the reader a debugging session.

## Prove it both ways

An invariant that never fails tests nothing. Every invariant needs:

1. A test where it **passes** on a correct contract under `examples/`.
2. A **broken contract** under `examples/broken/`, a copy of a correct one with exactly one bug and a comment saying what it is, and a test where the invariant **fails** on it.

Look at `examples/broken/no-expiry-token` and `crates/invarium-sep41/tests/allowances.rs` for the pattern.

## Build a suite for a new pattern

A suite is four pieces, all from the `invarium` crate:

1. **An action enum** for the steps a test can take.
2. **A model**: what a correct contract would hold. Update it in plain Rust, never by reading the contract.
3. **A scenario** implementing `Scenario`: `setup` registers the contract and builds the model, `apply` calls the contract and updates the model, `invariants` lists the rules, `describe` words each step for reports.
4. **A random generator**: `fn(&mut Rng) -> Action`, for `invarium::explore`.

The vesting suite in `crates/invarium-vesting/src/lib.rs` is the smallest complete example, at about 250 lines.
