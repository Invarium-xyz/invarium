/// One step against a SEP-41 token.
///
/// Accounts are indexes into the scenario's [`invarium::Actors`]; any `u8`
/// is valid and wraps around the cast. Amounts are signed on purpose, so
/// negative inputs are exercised too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Mint through the hook the user supplies (minting is not part of
    /// SEP-41).
    Mint {
        to: u8,
        amount: i128,
    },
    Transfer {
        from: u8,
        to: u8,
        amount: i128,
    },
    /// `live_for` is added to the current ledger to get
    /// `live_until_ledger`. Negative values ask for an allowance that ends in
    /// the past, which a token must reject unless `amount` is 0.
    Approve {
        from: u8,
        spender: u8,
        amount: i128,
        live_for: i32,
    },
    TransferFrom {
        spender: u8,
        from: u8,
        to: u8,
        amount: i128,
    },
    Burn {
        from: u8,
        amount: i128,
    },
    BurnFrom {
        spender: u8,
        from: u8,
        amount: i128,
    },
    /// Moves the ledger sequence forward, so allowances can expire.
    AdvanceLedger(u32),
}
