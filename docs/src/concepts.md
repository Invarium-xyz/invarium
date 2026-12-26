# Concepts

Invarium has five moving parts. The SEP-41, escrow and vesting suites are each built from them, and you can use them directly to write a suite for a pattern of your own.

## Actions

An action is one step a test can take against a contract, such as `Transfer { from, to, amount }` or `Release { deal }`. Each suite defines an enum of actions for its pattern.

Accounts are picked by number from a small, fixed cast (`Actors`): alice, bob, carol and dave. Any number works, because it wraps around the cast. Keeping the cast small makes collisions common, like an account sending to itself or approving the same spender twice, and those collisions are where accounting bugs hide.

Amounts are kept small, and a few are zero or negative on purpose, so the tests also check that bad input is refused.

## The model

The model is Invarium's own record of what the contract should hold if it is correct: balances, allowances, deals, what has vested. After each action the suite updates the model with what a correct contract would have done.

The model never looks at what the contract actually did. That separation is the point: the invariants compare the two afterwards.

## Scenarios

A scenario (`Scenario` trait) joins a contract to a model. It:

1. registers the contract in a fresh Soroban test environment,
2. turns each action into a contract call,
3. updates the model, and
4. describes each step in words for the report.

Because patterns like escrow and vesting have no standard interface, each suite asks you for a small adapter trait (`Sep41Target`, `EscrowTarget`, `VestingTarget`) that tells it how to call your contract.

## Invariants

An invariant (`Invariant` trait) is one rule that must hold after every step. It reads the contract's real state and compares it with the model:

```rust
pub trait Invariant<M> {
    fn name(&self) -> &'static str;
    fn check(&self, env: &Env, model: &M) -> Result<(), Violation>;
}
```

A failed check returns a `Violation` with the rule's name, a sentence about what went wrong, and the expected and actual values.

Every invariant in Invarium is tested both ways: it passes on a correct contract under `examples/`, and it fails on a deliberately broken one under `examples/broken/`.

## Runs, random runs and shrinking

`invarium::run` applies a fixed list of actions to a fresh environment and checks every invariant after setup and after each step. It stops at the first violation.

`invarium::explore` runs many random lists. Case number `i` uses seed `seed + i`, so any failing case can be replayed alone. Runs are repeatable: the same seed always gives the same sequences.

When a random case fails, `invarium::shrink` removes steps, first in large chunks and then one at a time, as long as the same invariant still breaks. What's left is usually two to five steps, which is short enough to read and turn into a regression test.

Each run uses a fresh environment with all authorizations mocked, so the suites explore accounting rather than signatures. Authorization rules need checks of their own.
