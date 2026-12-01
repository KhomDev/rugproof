//! Reference solution (INSTRUCTOR ONLY). The student fills `invariant` in
//! `../invariant/src/lib.rs`; this crate is the proof that a correct invariant
//! exists and that the harness accepts it. CI applies it to check solvability.
//!
//! The property: the value of one share never falls below its seed price, i.e.
//!
//! ```text
//! total_assets / total_shares >= seed_assets / seed_shares
//! ```
//!
//! Cross-multiplied so it is exact and integer-only. A correct vault can only
//! raise a share's value (deposits round shares down, redemptions round them
//! up, donations add assets with no shares). The flawed vault rounds the
//! redemption down, so over a sequence it gives the redeemer more assets per
//! share than the pool can back, and the share price sinks below the seed.
//!
//! This is the property honest users rely on when they deposit to earn yield:
//! the donation raises the price, and a redemption must not be able to take
//! more than its fair share of that gain.

use model::State;

pub fn invariant(state: &State) -> bool {
    if state.seed_shares == 0 {
        return true;
    }
    (state.total_assets as u128) * (state.seed_shares as u128)
        >= (state.seed_assets as u128) * (state.total_shares as u128)
}
