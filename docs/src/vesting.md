# Vesting

Crate: `invarium-vesting`. Checks linear vesting with a cliff.

## The rules the suite expects

- Nothing vests before the cliff.
- From the cliff on, the vested amount is `total * (now - start) / (end - start)`, rounded down.
- Everything has vested at `end`.
- A claim pays exactly what has vested and not been paid yet.

The suite deploys your contract with this schedule, chosen so rounding mistakes show up on most ledgers:

| total | start | cliff | end |
|---|---|---|---|
| 10,007 | 10 | 40 | 110 |

## Connect your contract

```rust
use invarium_vesting::{Schedule, VestingTarget};

struct Mine;

impl VestingTarget for Mine {
    fn deploy(env: &Env, token: &Address, beneficiary: &Address, s: Schedule) -> Address {
        env.register(MyVesting, (token.clone(), beneficiary.clone(), s.total, s.start, s.cliff, s.end))
    }

    fn claim(env: &Env, vesting: &Address) -> Result<(), String> {
        MyVestingClient::new(env, vesting)
            .try_claim()
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}
```

After `deploy`, the suite mints the full total to your contract.

## Actions

| Action | Meaning |
|---|---|
| `Claim` | The beneficiary claims everything due. |
| `AdvanceLedger(n)` | Move the ledger forward 0 to 15 ledgers in random runs, crossing the cliff and the end. |

## Invariants

| Name | Rule | Catches |
|---|---|---|
| `claimed-within-vested` | The beneficiary never holds more than has vested. | Rounding up, ignoring the cliff, paying ahead of schedule. |
| `claims-match` | After each claim the beneficiary holds exactly what had vested. | Claims that pay less than is due, or nothing. |
| `vesting-conserved` | The contract's and beneficiary's balances add up to the total. | Tokens that leak to another address or get stuck. |

## Proven against

| Broken contract | Bug | Caught by |
|---|---|---|
| `round-up-vesting` | Rounds the vested amount up. | `claimed-within-vested`, on a claim at the cliff. |
