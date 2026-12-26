# Invarium

**Ready-made invariant tests and fuzz harnesses for Soroban contracts.**

Invarium gives you property suites for the contract patterns everyone writes on Stellar: SEP-41 tokens, escrow and vesting. Point a suite at your contract, run `cargo test`, and Invarium drives it through random sequences of actions, checking after every step that money is conserved, permissions hold and failed calls leave state untouched.

> **Status: early development.** The SEP-41, escrow and vesting suites work today, each checked over random action sequences with shrinking and proven against deliberately broken contracts. See [Roadmap](#roadmap). APIs will change before 0.1.

## Why

Most Soroban contracts are tested with a handful of hand-written cases. The bugs that lose funds live in the sequences nobody wrote down: an allowance spent after it expired, a refund that runs after a release, a vesting claim that rounds up. Every team writing a token or an escrow re-derives the same rules from scratch. Invarium writes them once, so every project can reuse them and every fix helps everyone.

## Scope

In scope:

- **SEP-41 tokens:** supply conservation, balance and allowance accounting, allowance expiry, burn, and "failed calls change nothing".
- **Escrow:** deposited equals released plus refunded plus held; no double release; only the right party can release or refund; deadlines respected.
- **Vesting:** nothing before the cliff, vested amount never decreases, claimed never exceeds vested, everything claimable after the end.
- Two runners sharing the same actions: proptest on stable Rust inside `cargo test`, and cargo-fuzz on nightly for long runs.
- Readable failure reports: the action sequence that breaks a rule, with accounts shown as `alice`, `bob` and so on.

Out of scope for now: formal verification, non-Rust contracts, business logic beyond each pattern's core rules, and monitoring live networks.

## How it works

```text
your contract ──► Scenario ──────────► Driver ───────────► Invariants
                  (calls your contract  (applies a sequence  (checked after
                   and keeps a model of  of actions in a      setup and after
                   the expected state)   fresh test Env)      every action)
```

- **Actions** describe one step, such as `Transfer { from, to, amount }`. Accounts are picked by index from a small named cast ([`Actors`](crates/invarium/src/actors.rs)), so collisions like self-transfers come up often.
- **A scenario** ([`Scenario`](crates/invarium/src/driver.rs)) registers your contract, turns each action into a call through the contract's client, and updates a shadow model with what a correct contract would have done.
- **The driver** ([`run`](crates/invarium/src/driver.rs)) mocks auths, applies the actions in order, and checks every invariant after each step.
- **Invariants** implement one trait and compare the real contract with the model:

```rust
pub trait Invariant<M> {
    fn name(&self) -> &'static str;
    fn check(&self, env: &Env, model: &M) -> Result<(), Violation>;
}
```

When a rule breaks, the report shows the steps that led there:

```text
invariant broken: [balance-matches] balance does not match the model (expected 6, got -44)
    1. Deposit(10)
    2. Withdraw(4)
    3. Withdraw(50) -> rejected: insufficient balance
```

## Repository layout

```text
crates/
  invarium/          core: Invariant trait, Scenario driver, random runs, shrinking
  invarium-sep41/    SEP-41 tokens: supply, balances, allowances and expiry
  invarium-escrow/   escrow: money held equals deposits minus payouts; one payout per deal
  invarium-vesting/  vesting: claims never exceed what has vested
examples/
  token/ escrow/ vesting/   small known-good contracts each suite must pass
  broken/            deliberately buggy contracts each suite must catch
docs/                docs site (mdBook)
.github/             CI (fmt, clippy, tests, Wasm build, docs), issue forms, PR template
```

Planned: `fuzz/` with cargo-fuzz targets that share the same actions.

## Getting started

You need Rust (stable). Building the example contracts to Wasm needs the Stellar CLI (`stellar contract build`), v30 or later. The docs site builds with `mdbook build docs`.

```sh
git clone https://github.com/Invarium-xyz/invarium
cd invarium
cargo test
```

### Check your own token

Tell Invarium how to deploy and mint your token (SEP-41 doesn't cover those two steps), then let it run random sequences:

```rust
use invarium_sep41::{check, Sep41Target};

struct Mine;

impl Sep41Target for Mine {
    fn deploy(env: &Env) -> Address {
        let admin = Address::generate(env);
        env.register(MyToken, (admin, 7u32))
    }

    fn mint(env: &Env, token: &Address, to: &Address, amount: i128) -> Result<(), String> {
        MyTokenClient::new(env, token)
            .try_mint(to, &amount)
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}

#[test]
fn my_token_keeps_sep41_invariants() {
    check::<Mine>().cases(256).steps(32).run();
}
```

Each case is a fresh environment with four accounts (alice, bob, carol and dave) and up to 32 random mints, transfers, approvals, spends, burns and ledger advances. On the first broken rule, Invarium removes every step it can while the rule still breaks, and prints what's left:

```text
invariant broken: [allowances-match] alice's allowance on bob's balance does not match the model (ledger 18) (expected 371, got 0)
    1. bob approves alice for 371, live for 19 ledgers
    2. advance the ledger by 6
    3. advance the ledger by 12
found in case 0 (replay with INVARIUM_SEED=1), shrunk to 3 step(s)
```

That report is a real one: it's how Invarium found a bug in its own example token, where allowances lost their storage before they expired. Runs are repeatable by default; set `INVARIUM_SEED` to try other sequences, or call `invarium::run::<Sep41<Mine>>(&[...])` with a fixed list of actions.

Invarium isn't on crates.io yet, so depend on it by git path for now.

## Roadmap

- [x] Core driver, invariant trait, failure report
- [x] Example SEP-41 token with unit tests
- [x] SEP-41 suite: supply conservation and per-account balances, proven against a deliberately broken token
- [x] SEP-41 suite: allowance accounting and expiry
- [ ] SEP-41 suite: failed calls change nothing, burn-specific checks
- [x] Random sequences with shrinking and replayable seeds
- [x] Escrow adapter and invariants (conservation, payouts)
- [x] Vesting adapter and invariants (claimed within vested, conservation)
- [ ] cargo-fuzz templates sharing the same actions
- [ ] Guide: adding Invarium to an existing contract

## Contributing

Contributions are welcome, including through the Stellar Wave program on Drips. Start with [CONTRIBUTING.md](CONTRIBUTING.md), then pick an issue labelled `good first issue` or `Stellar Wave`. Please follow the [code of conduct](CODE_OF_CONDUCT.md), and report security issues privately as [SECURITY.md](SECURITY.md) describes.

## Prior art

Invarium builds on ideas from soroban-token-fuzzer, Stellar's [fuzzing guide](https://developers.stellar.org/docs/build/guides/testing/fuzzing), Runtime Verification's Komet, and Trail of Bits' reusable properties for Ethereum.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
