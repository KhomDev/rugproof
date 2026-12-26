//! Shared model for the "find it with an invariant" capstone.
//!
//! A round share/asset vault: users deposit assets and get shares, redeem
//! shares for assets. The two implementations (`flawed` and `fixed`) share
//! these types; the student writes an invariant that tells them apart.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct State {
    pub total_assets: u64,
    pub total_shares: u64,
    /// What a single user put in, in assets (for the exploit accounting).
    pub deposited: u64,
    /// What that user has taken out, in assets.
    pub withdrawn: u64,
    /// Assets the vault was seeded with, before any user operation.
    pub seed_assets: u64,
    /// Shares the vault was seeded with, before any user operation.
    pub seed_shares: u64,
}

/// One operation the harness applies to a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Deposit `amount` assets as one user; mints shares.
    Deposit(u64),
    /// Take out this many ASSETS; the vault decides how many shares that burns.
    Redeem(u64),
    /// Donate `amount` straight to the vault (no shares): the inflation setup.
    Donate(u64),
}

/// The interface both implementations expose. The harness (and the student's
/// invariant) only see this.
pub trait Vault {
    fn deposit(&mut self, amount: u64) -> Result<(), &'static str>;
    /// Pays out `assets` and returns the number of shares burned.
    fn redeem(&mut self, assets: u64) -> Result<u64, &'static str>;
    fn donate(&mut self, amount: u64);
    fn state(&self) -> State;
}

/// Apply a random operation sequence to any `Vault`, returning the final state.
/// The harness calls this against both implementations.
pub fn run<V: Vault>(vault: &mut V, ops: &[Op]) {
    for op in ops {
        match *op {
            Op::Deposit(a) => {
                let _ = vault.deposit(a);
            }
            Op::Redeem(s) => {
                let _ = vault.redeem(s);
            }
            Op::Donate(a) => vault.donate(a),
        }
    }
}
