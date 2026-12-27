# Add Invarium to your contract

This guide takes a SEP-41 token from no Invarium to a passing check. The escrow and vesting suites follow the same steps with their own adapter traits.

## 1. Let tests link your contract

Soroban contracts usually build only as `cdylib` (Wasm). Tests in another crate also need the Rust library, so add `lib`:

```toml
[lib]
crate-type = ["cdylib", "lib"]
```

## 2. Add the dependencies

Invarium isn't on crates.io yet, so depend on the repository:

```toml
[dev-dependencies]
soroban-sdk = { version = "30", features = ["testutils"] }
invarium = { git = "https://github.com/Invarium-xyz/invarium" }
invarium-sep41 = { git = "https://github.com/Invarium-xyz/invarium" }
```

Use the same `soroban-sdk` major version as Invarium (30 today), or Cargo will build two copies and the types won't match.

## 3. Write the adapter

Create `tests/invariants.rs` and tell Invarium how to deploy and mint your token:

```rust
use invarium_sep41::{check, Sep41Target};
use my_token::{MyToken, MyTokenClient};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

struct Mine;

impl Sep41Target for Mine {
    fn deploy(env: &Env) -> Address {
        let admin = Address::generate(env);
        env.register(MyToken, (admin, 7u32, String::from_str(env, "Mine"), String::from_str(env, "MINE")))
    }

    fn mint(env: &Env, token: &Address, to: &Address, amount: i128) -> Result<(), std::string::String> {
        MyTokenClient::new(env, token)
            .try_mint(to, &amount)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}

#[test]
fn keeps_sep41_invariants() {
    check::<Mine>().cases(256).steps(32).run();
}
```

Use the `try_` client methods in adapters. They return an error instead of panicking when your contract refuses a call, and a refusal is often the correct answer.

## 4. Run it

```sh
cargo test --test invariants
```

A pass prints nothing special. A failure looks like this:

```text
invariant broken: [allowances-match] alice's allowance on bob's balance does not match the model (ledger 18) (expected 371, got 0)
    1. bob approves alice for 371, live for 19 ledgers
    2. advance the ledger by 6
    3. advance the ledger by 12
found in case 0 (replay with INVARIUM_SEED=1), shrunk to 3 step(s)
```

Read it from the top:

1. **Which rule broke**, in brackets, and what it means.
2. **Expected and actual values.** Expected is what a correct contract would hold.
3. **The steps.** Every step is needed: Invarium removed all the others. Rejected calls are marked `-> rejected` with your contract's error.
4. **How to replay it.**

## 5. Keep the failure as a regression test

Copy the steps into a fixed sequence so the bug stays fixed:

```rust
#[test]
fn allowance_survives_until_it_expires() {
    use invarium_sep41::{Action::*, Sep41};
    invarium::run::<Sep41<Mine>>(&[
        Approve { from: 1, spender: 0, amount: 371, live_for: 19 },
        AdvanceLedger(18),
    ])
    .unwrap_or_else(|f| panic!("{f}"));
}
```

Accounts are numbered in the order alice (0), bob (1), carol (2), dave (3).

## 6. Run more cases in CI

The defaults (seed 41) keep local runs repeatable. In CI you can add a job that tries new sequences each time, for example by setting `INVARIUM_SEED` to the run number and raising `cases`. A failure there prints its seed, so you can replay it locally.

## Long runs with a fuzzer

For runs of hours rather than seconds, Stellar's [fuzzing guide](https://developers.stellar.org/docs/build/guides/testing/fuzzing) shows how to set up cargo-fuzz for a contract. A cargo-fuzz target that reuses Invarium's actions is on the roadmap.
