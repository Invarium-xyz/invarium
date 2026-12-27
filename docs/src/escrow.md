# Escrow

Crate: `invarium-escrow`. Escrows have no standard interface, so you connect yours through a small adapter.

## The rules the suite expects

- A deposit needs a positive amount that the depositor holds.
- A deal pays out exactly once: by **release** to the beneficiary at any time, or by **refund** to the depositor after its deadline.

If your escrow follows different rules (for example, only an arbiter can release), the model won't match. Write your own scenario from the same parts, as [Writing a new invariant](writing-invariants.md) describes.

## Connect your escrow

```rust
use invarium_escrow::EscrowTarget;

struct Mine;

impl EscrowTarget for Mine {
    fn deploy(env: &Env, token: &Address) -> Address {
        env.register(MyEscrow, (token.clone(),))
    }

    fn deposit(env: &Env, escrow: &Address, depositor: &Address, beneficiary: &Address,
               amount: i128, deadline: u32) -> Result<u32, String> {
        MyEscrowClient::new(env, escrow)
            .try_deposit(depositor, beneficiary, &amount, &deadline)
            .map(|r| r.unwrap())
            .map_err(|e| format!("{e:?}"))
    }

    fn release(env: &Env, escrow: &Address, id: u32) -> Result<(), String> { /* ... */ }
    fn refund(env: &Env, escrow: &Address, id: u32) -> Result<(), String> { /* ... */ }
}

#[test]
fn my_escrow_keeps_its_invariants() {
    use invarium_escrow::{random_action, Escrow};
    if let Err(cx) = invarium::explore::<Escrow<Mine>, _>(1, 256, 32, random_action) {
        panic!("{}", cx.failure);
    }
}
```

The suite creates a test Stellar Asset Contract token and mints 1,000 to each of four accounts before deploying your escrow with that token.

## Actions

| Action | Meaning |
|---|---|
| `Deposit { from, to, amount, lasts }` | Lock `amount` from `from` for `to`, with the deadline `lasts` ledgers from now. |
| `Release { deal }` | Release one of the deals created so far (the number wraps around them). |
| `Refund { deal }` | Refund one of the deals created so far. |
| `AdvanceLedger(n)` | Move the ledger forward. |

## Invariants

| Name | Rule | Catches |
|---|---|---|
| `escrow-conserved` | The escrow's token balance equals deposits minus releases minus refunds. | Paying a deal twice, paying from the wrong pool, payouts that never happen. |
| `payouts-match` | Every account's token balance equals the model's. | Paying the wrong party, refunds before the deadline, deposits taken twice. |

## Proven against

| Broken escrow | Bug | Caught by |
|---|---|---|
| `double-release-escrow` | `release` never marks the deal as released. | `escrow-conserved`, on the second release while another deal is open. |
