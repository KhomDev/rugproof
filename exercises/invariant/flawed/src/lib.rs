//! The FLAWED implementation. `redeem` burns `floor(assets * S / A)` shares,
//! which under-burns by up to one share per call. One call looks fine; many
//! small redemptions let the caller take assets without paying their share of
//! the pool. Do not read this to "find the bug" by eye — write the invariant.

use model::{State, Vault};

/// A share/asset vault seeded at `seed_assets : seed_shares`.
#[derive(Debug, Clone)]
pub struct FlawedVault {
    total_assets: u64,
    total_shares: u64,
    user_shares: u64,
    deposited: u64,
    withdrawn: u64,
}

impl FlawedVault {
    pub fn new(seed_assets: u64, seed_shares: u64) -> Self {
        FlawedVault {
            total_assets: seed_assets,
            total_shares: seed_shares,
            user_shares: 0,
            deposited: 0,
            withdrawn: 0,
        }
    }
}

impl Vault for FlawedVault {
    fn deposit(&mut self, amount: u64) -> Result<(), &'static str> {
        let minted = if self.total_shares == 0 {
            amount
        } else {
            (amount as u128 * self.total_shares as u128 / self.total_assets as u128) as u64
        };
        self.total_assets += amount;
        self.total_shares += minted;
        self.user_shares += minted;
        self.deposited += amount;
        Ok(())
    }

    fn redeem(&mut self, assets: u64) -> Result<u64, &'static str> {
        if assets == 0 || assets > self.total_assets {
            return Err("bad amount");
        }
        // BUG: floor under-burns the caller.
        let shares =
            (assets as u128 * self.total_shares as u128 / self.total_assets as u128) as u64;
        if shares > self.user_shares {
            return Err("insufficient shares");
        }
        self.total_assets -= assets;
        self.total_shares -= shares;
        self.user_shares -= shares;
        self.withdrawn += assets;
        Ok(shares)
    }

    fn donate(&mut self, amount: u64) {
        self.total_assets += amount;
    }

    fn state(&self) -> State {
        State {
            total_assets: self.total_assets,
            total_shares: self.total_shares,
            deposited: self.deposited,
            withdrawn: self.withdrawn,
        }
    }
}
