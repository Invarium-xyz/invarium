# Invarium

[![CI](https://github.com/Invarium-xyz/invarium/actions/workflows/ci.yml/badge.svg)](https://github.com/Invarium-xyz/invarium/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![soroban-sdk 30](https://img.shields.io/badge/soroban--sdk-30-7d00ff.svg)](https://docs.rs/soroban-sdk)
[![Docs](https://img.shields.io/badge/docs-invarium--xyz.github.io-0e8a16.svg)](https://invarium-xyz.github.io/invarium/)

**Ready-made invariant tests for Soroban contracts: SEP-41 tokens, escrow and vesting.**

Point a suite at your contract and Invarium runs it through hundreds of random sequences of actions in the Soroban test environment, checking after every step that money is conserved, allowances behave and payouts happen exactly once. When a rule breaks, it shrinks the sequence to the few steps that still break it.

> **Status: early development.** The SEP-41, escrow and vesting suites work today, each proven against deliberately broken contracts. APIs will change before 0.1, and Invarium isn't on crates.io yet. See the [roadmap](#roadmap).

## Why

Most Soroban contracts are tested with a handful of hand-written cases. The bugs that lose funds live in the sequences nobody wrote down: an allowance spent after it expired, a refund that runs after a release, a vesting claim that rounds up. Every team writing a token or an escrow re-derives the same rules from scratch. Invarium writes them once, so every project can reuse them and every fix helps everyone.

## Scope

Working today:

- **SEP-41 tokens:** supply conservation, per-account balances, and allowance accounting including expiry.
- **Escrow:** money held equals deposits minus payouts; each deal pays out once, to the right party; refunds wait for the deadline.
- **Vesting:** claims never exceed what has vested, each claim pays everything due, and no tokens go missing.
- **Random runs with shrinking:** hundreds of generated sequences per suite, repeatable from a seed, cut down to the few steps that break a rule.
- **Readable reports**, with accounts shown as alice, bob, carol and dave.

Planned (good first contributions): "failed calls change nothing" and burn checks for tokens, escrow deadline and authorization rules, more vesting rules, cargo-fuzz targets that reuse the same actions, and the Stellar Asset Contract as a target.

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
- **The driver** ([`run`](crates/invarium/src/driver.rs)) mocks auths, applies the actions in order, and checks every invariant after each step. [`explore`](crates/invarium/src/random.rs) runs many random sequences and shrinks the first failure.
- **Invariants** implement one trait and compare the real contract with the model:

```rust
pub trait Invariant<M> {
    fn name(&self) -> &'static str;
    fn check(&self, env: &Env, model: &M) -> Result<(), Violation>;
}
```

The [concepts page](docs/src/concepts.md) explains each part in more detail.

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

Full docs: **https://invarium-xyz.github.io/invarium/** (source in [`docs/`](docs/src/introduction.md); build locally with `mdbook build docs`).


You need Rust (stable). Building the example contracts to Wasm needs the Stellar CLI (`stellar contract build`), v30 or later. The docs site builds with `mdbook build docs`.

```sh
git clone https://github.com/Invarium-xyz/invarium
cd invarium
cargo test
```

To see it catch bugs in under a minute:

```sh
cargo run -p invarium-sep41 --example catch_a_bug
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
- [x] Docs site with a page per suite and guides for adding Invarium and writing invariants

## Contributing

Contributions are welcome, including through the Stellar Wave program on Drips. Start with [CONTRIBUTING.md](CONTRIBUTING.md), then pick an issue labelled `good first issue` or `Stellar Wave` and comment to ask for it. The [docs](docs/src/writing-invariants.md) explain how to add an invariant and prove it with a broken contract.

Please follow the [code of conduct](CODE_OF_CONDUCT.md), and report security issues privately as [SECURITY.md](SECURITY.md) describes.

## Maintainers

| Maintainer | GitHub |
|---|---|
| Fayokunmi | [@Fayyo](https://github.com/Fayyo) |

Questions and ideas: open an [issue](https://github.com/Invarium-xyz/invarium/issues) and mention @Fayyo.

## Contributors

Thanks to everyone who has helped build Invarium.

[![Contributors](https://contrib.rocks/image?repo=Invarium-xyz/invarium)](https://github.com/Invarium-xyz/invarium/graphs/contributors)

## Prior art

Invarium builds on ideas from soroban-token-fuzzer, Stellar's [fuzzing guide](https://developers.stellar.org/docs/build/guides/testing/fuzzing), Runtime Verification's Komet, and Trail of Bits' reusable properties for Ethereum.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
