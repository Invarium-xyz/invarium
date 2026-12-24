# Contributing to Invarium

Thanks for helping. Invarium is a shared safety net for Soroban contracts, so every invariant you add protects every project that uses it.

## Before you start

1. Find an issue labelled `good first issue` or `Stellar Wave`, or open one describing what you want to change.
2. Comment on the issue to ask for it, and wait to be assigned. This avoids two people building the same thing.
3. One pull request per issue, please.

## Setting up

```sh
rustup target add wasm32v1-none   # only needed to build contracts to Wasm, with `stellar contract build`
cargo test
```

## The checks CI runs

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

Run them locally before you push.

## Writing an invariant

- **One rule per type.** Give it a short, stable `name()` like `supply-conserved`. That name shows up in reports and people will search for it.
- **Prove it both ways.** Every new invariant needs a test that passes on a correct contract (for tokens, `examples/token`) and a test that fails on a deliberately broken one under `examples/broken/`. An invariant that never fails is not testing anything.
- **Write messages for contract authors.** "allowance for bob on alice's balance does not match the model (expected 250, got 400)" is useful; "assertion failed" is not.
- **Read, don't write.** Invariants should only read contract state. Changing state belongs in the scenario's `apply`.

## Commit messages

Use the imperative mood ("Add allowance expiry invariant"), keep the first line under about 70 characters, and explain the why in the body when it isn't obvious.

## License

By contributing, you agree that your contributions are dual licensed under MIT and Apache-2.0, as described in the README.
