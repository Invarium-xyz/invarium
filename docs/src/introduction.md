# Introduction

Invarium is a Rust library of ready-made invariant tests for Soroban smart contracts. It covers three patterns that most Stellar projects write at some point: SEP-41 tokens, escrow and vesting.

You connect your contract to a suite with a few lines of code. Invarium then runs it through hundreds of random sequences of actions in the Soroban test environment and checks, after every single step, that the rules of the pattern still hold. When a rule breaks, it cuts the sequence down to the fewest steps that still break it and prints them.

## Why

Hand-written tests check the cases their author thought of. The costly bugs sit in the sequences nobody thought of: an allowance spent after it expired, a deal paid out twice when two deals are open, a vesting claim that rounds up by one unit.

Every team building a token, an escrow or a vesting contract writes the same rules again. Invarium writes them once, tests each rule against a contract that is deliberately broken to prove the rule can fail, and lets every project reuse them.

## What a run looks like

```text
invariant broken: [allowances-match] alice's allowance on bob's balance does not match the model (ledger 18) (expected 371, got 0)
    1. bob approves alice for 371, live for 19 ledgers
    2. advance the ledger by 6
    3. advance the ledger by 12
found in case 0 (replay with INVARIUM_SEED=1), shrunk to 3 step(s)
```

This report is real. It's how Invarium found a bug in its own example token: allowances were stored with a time to live that never got extended, so they disappeared before their expiry ledger.

## What Invarium is not

- **Not an audit.** A passing suite means your contract survived the sequences Invarium tried. Keep your audits and reviews.
- **Not formal verification.** Invarium samples sequences; it doesn't prove properties for all inputs. Tools like Runtime Verification's Komet do that.
- **Not a check of your business logic.** Each suite checks the core rules of its pattern. Rules specific to your product need tests of their own, which you can write with the same building blocks.

## Status

Invarium is in early development and not yet on crates.io. The SEP-41, escrow and vesting suites run today; see the [roadmap in the README](https://github.com/Invarium-xyz/invarium#roadmap).
