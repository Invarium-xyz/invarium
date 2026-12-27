#!/usr/bin/env bash
# Applies .github/main-ruleset.json to the repository's default branch.
#
#   REPO=Invarium-xyz/invarium bash .github/scripts/apply-ruleset.sh
#
# The ruleset blocks direct pushes, force pushes and deletion of main;
# requires a pull request with one approval from the code owner (@Fayyo),
# re-approval after new pushes, resolved review threads, and passing CI
# jobs (check, contracts, docs). Repository admins can bypass it.
# Rulesets need the repository to be public on a free plan.
# Rerunning updates the existing ruleset instead of adding a second one.

set -euo pipefail

REPO="${REPO:-Invarium-xyz/invarium}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RULESET="$HERE/../main-ruleset.json"

id="$(gh api "repos/$REPO/rulesets" --jq '.[] | select(.name == "Protect main") | .id' || true)"
if [[ -n "$id" ]]; then
  gh api -X PUT "repos/$REPO/rulesets/$id" --input "$RULESET" --jq '"updated ruleset \(.id): \(.name)"'
else
  gh api -X POST "repos/$REPO/rulesets" --input "$RULESET" --jq '"created ruleset \(.id): \(.name)"'
fi
