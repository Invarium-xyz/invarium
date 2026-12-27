#!/usr/bin/env bash
# Creates Invarium's labels and starter issues in one run.
#
#   REPO=Invarium-xyz/invarium .github/scripts/create-issues.sh            # create
#   DRY_RUN=1 .github/scripts/create-issues.sh                             # print only
#
# Needs the GitHub CLI (gh), signed in with write access to the repo.
# Safe to run twice: labels are created only if missing, and an issue is
# skipped when one with the same title already exists.

set -euo pipefail

REPO="${REPO:-Invarium-xyz/invarium}"
DRY_RUN="${DRY_RUN:-0}"

existing_titles=""
if [[ "$DRY_RUN" != "1" ]]; then
  existing_titles="$(gh api "repos/$REPO/issues?state=all&per_page=100" --jq '.[].title')"
fi

label() { # name color description
  if [[ "$DRY_RUN" == "1" ]]; then echo "label: $1"; return; fi
  if ! gh api "repos/$REPO/labels/$(jq -rn --arg s "$1" '$s|@uri')" >/dev/null 2>&1; then
    gh api "repos/$REPO/labels" -f name="$1" -f color="$2" -f description="$3" >/dev/null
    echo "created label: $1"
  fi
}

issue() { # title labels(comma-separated) body
  local title="$1" labels="$2" body="$3"
  if [[ "$DRY_RUN" == "1" ]]; then
    printf '\n=== %s [%s]\n%s\n' "$title" "$labels" "$body"
    return
  fi
  if grep -Fxq -- "$title" <<<"$existing_titles"; then
    echo "skip (exists): $title"
    return
  fi
  local args=(-f title="$title" -f body="$body")
  IFS=',' read -ra ls <<<"$labels"
  for l in "${ls[@]}"; do args+=(-f "labels[]=$l"); done
  gh api "repos/$REPO/issues" "${args[@]}" --jq '.html_url'
}

label "Stellar Wave"      "7d00ff" "Open to Stellar Wave contributors on Drips"
label "good first issue"  "7057ff" "Small, well-scoped first contribution"
label "complexity: trivial" "c2e0c6" "Drips Wave complexity: trivial"
label "complexity: medium"  "fbca04" "Drips Wave complexity: medium"
label "complexity: high"    "d93f0b" "Drips Wave complexity: high"
label "area: core"    "1d76db" "crates/invarium"
label "area: sep41"   "1d76db" "crates/invarium-sep41"
label "area: escrow"  "1d76db" "crates/invarium-escrow"
label "area: vesting" "1d76db" "crates/invarium-vesting"
label "area: docs"    "0e8a16" "docs/ and README"
label "area: ci"      "0e8a16" ".github/workflows"

issue "feat(sep41): add a failed-calls-change-nothing invariant" \
  "Stellar Wave,complexity: medium,area: sep41" \
"## Summary

When a token refuses a call (for example a transfer larger than the balance), every balance and allowance must stay exactly as it was. Today a token that debits the sender before refusing is caught by \`balances-match\`, but the report doesn't say that a *refused* call changed state. Add an invariant that says so directly.

## Acceptance Criteria

- [ ] The scenario records a snapshot of all balances and allowances before each action that the model expects to be refused.
- [ ] New invariant \`failed-calls-change-nothing\` compares the snapshot with the state after a refused call and names the action and the field that changed.
- [ ] A broken token in \`examples/broken/\` that debits before checking the balance is caught by this invariant, with a test.
- [ ] The example token still passes \`check()\` with the default settings.
- [ ] \`docs/src/sep41.md\` lists the new invariant.

## Tech Stack

Rust, soroban-sdk 30 (testutils), \`invarium\` core (\`Invariant\`, \`Scenario\`)."

issue "test(sep41): run the SEP-41 suite against the Stellar Asset Contract" \
  "Stellar Wave,complexity: medium,area: sep41" \
"## Summary

The Stellar Asset Contract (SAC) is the most used token on Soroban. Running the SEP-41 suite against it checks the suite's model against the reference behaviour and shows users it works on real tokens. Any difference between the SAC and the model is either a model bug or a documented SAC rule.

## Acceptance Criteria

- [ ] A \`Sep41Target\` impl that registers a SAC with \`env.register_stellar_asset_contract_v2\` and mints through \`StellarAssetClient\`.
- [ ] A test that runs \`check()\` against it with at least 128 cases.
- [ ] Any rule where the SAC differs from the model is either fixed in the model or written up in \`docs/src/sep41.md\`, with a test that pins it.

## Tech Stack

Rust, soroban-sdk 30 (testutils, \`StellarAssetClient\`), \`invarium-sep41\`."

issue "feat(sep41): check that a token accepts and refuses the right calls" \
  "Stellar Wave,complexity: medium,area: sep41" \
"## Summary

The model already knows whether a correct token would accept each call (its update methods return \`bool\`), but the scenario throws that away. A token that refuses a valid transfer without changing state is only caught later, or not at all. Keep the expectation and add an \`outcomes-match\` invariant.

## Acceptance Criteria

- [ ] \`Model\` stores the last action's expected outcome next to the actual one.
- [ ] New invariant \`outcomes-match\` fails when a call was accepted but should have been refused, or the reverse, and names the call.
- [ ] A broken token that refuses every zero-amount transfer is caught, with a test.
- [ ] The example token still passes \`check()\`.

## Tech Stack

Rust, soroban-sdk 30, \`invarium-sep41\`."

issue "test(escrow): prove refunds before the deadline are refused" \
  "Stellar Wave,good first issue,complexity: trivial,area: escrow" \
"## Summary

The escrow model only allows a refund after the deadline, but no broken contract proves the suite catches an early refund yet. Add one.

## Acceptance Criteria

- [ ] \`examples/broken/early-refund-escrow\`: a copy of \`examples/escrow\` with the deadline check removed, and a comment saying so.
- [ ] A fixed-sequence test in \`crates/invarium-escrow/tests/\` showing the suite catches it, naming the invariant that fires.
- [ ] A random-run test showing \`explore\` finds it.

## Tech Stack

Rust, soroban-sdk 30, \`invarium-escrow\`."

issue "feat(escrow): check who may release and refund, without mocked auths" \
  "Stellar Wave,complexity: high,area: escrow" \
"## Summary

The driver mocks all authorizations, so the suites check accounting but not *who* may act. An escrow where anyone can release a deal passes today. Add an opt-in mode that records the auths each call required and checks that only the depositor authorized a release or refund.

## Acceptance Criteria

- [ ] A way to run a scenario that inspects \`env.auths()\` after each call (or uses \`mock_auths\` for exactly the expected signer).
- [ ] New escrow invariant \`only-depositor-settles\`.
- [ ] A broken escrow where release requires no auth is caught, with a test.
- [ ] Docs explain the mode and its limits.

## Tech Stack

Rust, soroban-sdk 30 (testutils auth APIs), \`invarium\` core, \`invarium-escrow\`."

issue "feat(vesting): add vested-never-decreases and a broken contract that ignores the cliff" \
  "Stellar Wave,complexity: medium,area: vesting" \
"## Summary

Two vesting rules aren't checked yet: the vested amount reported by the contract never goes down as ledgers advance, and nothing is claimable before the cliff. Add both, each proven by a broken contract.

## Acceptance Criteria

- [ ] \`VestingTarget\` gains an optional \`vested()\` read (default: not supported) so the suite can compare the contract's own number.
- [ ] Invariant \`vested-never-decreases\`.
- [ ] \`examples/broken/no-cliff-vesting\` is caught by \`claimed-within-vested\` before the cliff, with a test.
- [ ] \`docs/src/vesting.md\` updated.

## Tech Stack

Rust, soroban-sdk 30, \`invarium-vesting\`."

issue "feat(vesting): let the scenario use custom and random schedules" \
  "Stellar Wave,complexity: medium,area: vesting" \
"## Summary

The vesting suite always deploys \`DEFAULT_SCHEDULE\`. Bugs that only show up with a cliff equal to the start, a very short schedule or a huge total are missed. Let users pass a schedule, and let random runs pick one per case.

## Acceptance Criteria

- [ ] A way to choose the schedule (for example a \`Vesting::with_schedule\` scenario or a generic parameter).
- [ ] Random runs draw schedules covering cliff = start, cliff = end, end - start = 1 and totals near \`i128::MAX / 10^7\`.
- [ ] The reference contract passes; \`round-up-vesting\` is still caught.

## Tech Stack

Rust, soroban-sdk 30, \`invarium\` (\`Rng\`), \`invarium-vesting\`."

issue "feat(fuzz): add a cargo-fuzz target that reuses the SEP-41 actions" \
  "Stellar Wave,complexity: high,area: core" \
"## Summary

Random runs in \`cargo test\` cover seconds. For hours-long runs, add a \`fuzz/\` crate with a cargo-fuzz target that decodes the same SEP-41 actions from fuzzer input and panics on any violation, following Stellar's fuzzing guide.

## Acceptance Criteria

- [ ] \`fuzz/\` crate (outside the workspace) with target \`sep41\` against \`examples/token\`.
- [ ] Actions decoded with the \`arbitrary\` crate re-exported by soroban-sdk testutils.
- [ ] \`cargo +nightly fuzz run sep41 -- -max_total_time=60\` runs clean on the example token and finds \`extra-credit-token\`.
- [ ] A short section in \`docs/src/adding-to-your-contract.md\`.

## Tech Stack

Rust nightly, cargo-fuzz (libFuzzer), arbitrary, soroban-sdk 30."

issue "feat(core): print a ready-to-paste regression test with each failure" \
  "Stellar Wave,complexity: medium,area: core" \
"## Summary

After shrinking, users copy the steps into a fixed sequence by hand. Print it for them: a complete \`#[test]\` function that replays the failure with \`invarium::run\`.

## Acceptance Criteria

- [ ] \`Failure\` (or \`Counterexample\`) can render the actions as Rust source, using each suite's action syntax.
- [ ] \`invarium_sep41::Check::run\` appends the snippet to its panic message.
- [ ] A test pastes a generated snippet into a fixed test and shows it fails the same way.

## Tech Stack

Rust, \`invarium\` core, \`invarium-sep41\`."

issue "ci: run a longer random check with a new seed every night" \
  "Stellar Wave,good first issue,complexity: trivial,area: ci" \
"## Summary

CI runs the suites with a fixed seed, so it always tries the same sequences. Add a scheduled workflow that runs more cases with a new seed each night, so new sequences get tried without making pull request checks flaky.

## Acceptance Criteria

- [ ] \`.github/workflows/nightly.yml\` on a daily schedule and manual trigger.
- [ ] Sets \`INVARIUM_SEED\` from the run number and raises the number of cases.
- [ ] On failure, the log shows the seed so it can be replayed locally.

## Tech Stack

GitHub Actions, Rust stable."
