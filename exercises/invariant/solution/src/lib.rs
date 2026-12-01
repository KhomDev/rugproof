//! Reference solution (INSTRUCTOR ONLY). The student fills `invariant` in
//! `../invariant/src/lib.rs`; this crate is the proof that a correct invariant
//! exists and that the harness accepts it. CI applies it to check solvability.
//!
//! The property: a user can never withdraw more than they deposited. In the
//! flawed vault, repeated floor round-downs let `withdrawn` exceed `deposited`;
//! in the fixed vault (ceil round-up) it never does.

use model::State;

pub fn invariant(state: &State) -> bool {
    state.withdrawn <= state.deposited
}
