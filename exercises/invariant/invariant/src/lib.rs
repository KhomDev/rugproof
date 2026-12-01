//! CAPSTONE: find a rounding bug by writing an INVARIANT, not by reading.
//!
//! There is a `flawed` vault and a `fixed` vault behind the same `model::Vault`
//! trait. They differ in one line of `redeem` rounding. Reading them closely
//! will not tell you which behaviour is wrong at a glance; the bug only shows
//! up after many small redemptions.
//!
//! Your task is NOT to fix anything. Write `invariant(&State) -> bool`, a
//! property that is FALSE for the state a random operation sequence leaves the
//! FLAWED vault in (the harness searches sequences until one breaks it), and
//! TRUE for every state the FIXED vault reaches.
//!
//! The harness rejects the trivial answers: `|_| true` never fails on flawed,
//! and `|_| false` never passes on fixed. Only a real property (for example,
//! "a user never withdraws more value than they deposited plus their fair share
//! of donations") separates the two.
//!
//! Run: `cargo test -p invariant`

use model::{run, Op, State, Vault};

/// YOUR invariant: return `true` when the state is acceptable.
///
/// It must be a real economic property of the pool, not a snapshot of one
/// sequence. Start from: does `withdrawn <= deposited` hold, and why would a
/// correct vault guarantee it while the flawed one does not?
pub fn invariant(state: &State) -> bool {
    // TODO: replace with a property that a correct vault always satisfies and
    // the flawed one, after a suitable sequence, violates.
    let _ = state;
    todo!("write an invariant that fails on the flawed vault and passes on the fixed one")
}

/// The harness: apply `ops` to `vault`, then check the invariant. Returns the
/// final state so a failing sequence can be printed.
pub fn run_and_check<V: Vault>(vault: &mut V, ops: &[Op]) -> (State, bool) {
    run(vault, ops);
    let s = vault.state();
    (s, invariant(&s))
}
