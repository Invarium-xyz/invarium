# SEP-41 tokens

Crate: `invarium-sep41`. Works with any token that implements the SEP-41 interface, read through the SDK's `TokenClient`.

## Connect your token

SEP-41 doesn't say how a token is created or minted, so you supply those two steps:

```rust
use invarium_sep41::Sep41Target;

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
```

Then run random sequences:

```rust
#[test]
fn my_token_keeps_sep41_invariants() {
    invarium_sep41::check::<Mine>().cases(256).steps(32).run();
}
```

`run()` panics with the shrunk report. `try_run()` returns it instead, which is handy when you want to assert on it.

## Actions

| Action | Calls | A correct token accepts it when |
|---|---|---|
| `Mint { to, amount }` | your `mint` | `amount >= 0` |
| `Transfer { from, to, amount }` | `transfer` | `0 <= amount <= balance(from)`; `from == to` leaves the balance as it was |
| `Approve { from, spender, amount, live_for }` | `approve` with `live_until_ledger = now + live_for` | `amount >= 0`, and `live_until_ledger >= now` unless `amount` is 0 |
| `TransferFrom { spender, from, to, amount }` | `transfer_from` | `amount >= 0`, `amount <=` the live allowance, `amount <= balance(from)` |
| `Burn { from, amount }` | `burn` | `0 <= amount <= balance(from)` |
| `BurnFrom { spender, from, amount }` | `burn_from` | as `TransferFrom`, without a receiver |
| `AdvanceLedger(n)` | sets the ledger sequence | always |

Random sequences use four accounts, amounts mostly between 1 and 500 with some zeros and negatives, approvals lasting from 5 ledgers in the past to 20 in the future, and ledger advances of 0 to 15.

## Invariants

| Name | Rule | Catches |
|---|---|---|
| `supply-conserved` | The balances of all accounts add up to minted minus burned. | Transfers that create or destroy tokens. |
| `balances-match` | Every account's balance equals the model's. | Wrong debits or credits, refused calls that changed balances, accepted calls a correct token refuses. |
| `allowances-match` | Every owner and spender pair's allowance equals the model's: `approve` replaces, spending lowers it by exactly the amount, an expired allowance reads as 0. | Approvals that add up, allowances that never expire or vanish early, spends that don't lower the allowance. |

## Proven against

| Broken token | Bug | Caught by |
|---|---|---|
| `extra-credit-token` | Credits one extra unit on every transfer. | `supply-conserved`, on the first transfer. |
| `no-expiry-token` | Never checks `live_until_ledger`. | `allowances-match`, as soon as an allowance expires. |
| `additive-approve-token` | `approve` adds to the old allowance. | `allowances-match`, on the second approve. |

The suite also found a real bug in Invarium's own example token: allowances were given the minimum storage lifetime and disappeared before their expiry ledger.

## Replaying a failure

Runs use seed 41 unless you set one. The report names the seed of the failing case:

```text
found in case 3 (replay with INVARIUM_SEED=44), shrunk to 2 step(s)
```

Run the test again with `INVARIUM_SEED=44` to replay that case, or copy the printed steps into a fixed list for `invarium::run`.
