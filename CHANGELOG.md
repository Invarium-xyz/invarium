# Changelog

All notable changes to Invarium are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0, minor versions may change the API.

## [Unreleased]

### Added

- The docs site is published to GitHub Pages at https://invarium-xyz.github.io/invarium/ on every push to `main`, and the README links to it.

### Fixed

- The docs site's 404 page now loads its styles and links correctly under `/invarium/`.

## [0.1.0] - 2026-12-28

First release. Invarium is not on crates.io yet; depend on it by git.

### Added

- **Core (`invarium`):** the `Invariant` trait and `Violation`, the `Scenario` trait and `run` driver that checks every invariant after setup and after each action, named test accounts (`Actors`), numbered failure reports, and random runs (`explore`) with a deterministic generator (`Rng`) and shrinking (`shrink`). Runs are repeatable from a seed.
- **SEP-41 tokens (`invarium-sep41`):** `Sep41Target` adapter, actions for mint, transfer, approve, transfer_from, burn, burn_from and ledger advances, a model of a correct token, invariants `supply-conserved`, `balances-match` and `allowances-match`, and `check::<T>()` for random runs with `INVARIUM_SEED` replay.
- **Escrow (`invarium-escrow`):** `EscrowTarget` adapter, deposit, release, refund and ledger actions, invariants `escrow-conserved` and `payouts-match`.
- **Vesting (`invarium-vesting`):** `VestingTarget` adapter for linear vesting with a cliff, claim and ledger actions, invariants `claimed-within-vested`, `claims-match` and `vesting-conserved`.
- **Example contracts:** a SEP-41 token, an escrow and a vesting contract that every suite must pass.
- **Broken contracts** that prove each suite can fail: a token that credits an extra unit, a token whose allowances never expire, a token whose approvals add up, an escrow that pays a deal twice, and a vesting contract that rounds up.
- `catch_a_bug` demo: `cargo run -p invarium-sep41 --example catch_a_bug`.
- Docs site (mdBook) with pages for each suite and guides for adding Invarium to a contract and writing new invariants.
- CI jobs `check` (fmt, clippy, tests), `contracts` (Wasm build with the Stellar CLI) and `docs` (mdBook build).
- Contributing guide, code of conduct, security policy, issue forms, pull request template, CODEOWNERS, and a ruleset that protects `main`.

### Fixed

- The example token's allowances now live until their `live_until_ledger`. They used to keep the minimum storage lifetime and disappear early. Invarium's own random check found this.

[Unreleased]: https://github.com/Invarium-xyz/invarium/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Invarium-xyz/invarium/releases/tag/v0.1.0
