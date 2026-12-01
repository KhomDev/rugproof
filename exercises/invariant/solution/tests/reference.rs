//! Proves the capstone is solvable: the reference invariant (in the `solution`
//! crate) satisfies both obligations. CI runs this; a student never needs it.
extern crate fixed;
extern crate flawed;
extern crate solution;

use fixed::FixedVault;
use flawed::FlawedVault;
use model::{Op, State, Vault};
use solution::invariant;

fn state_after_flawed(ops: &[Op]) -> State {
    let mut v = FlawedVault::new(1_000_000, 500_000);
    for op in ops {
        match *op {
            Op::Deposit(a) => {
                let _ = v.deposit(a);
            }
            Op::Redeem(s) => {
                let _ = v.redeem(s);
            }
            Op::Donate(a) => v.donate(a),
        }
    }
    v.state()
}

fn state_after_fixed(ops: &[Op]) -> State {
    let mut v = FixedVault::new(1_000_000, 500_000);
    for op in ops {
        match *op {
            Op::Deposit(a) => {
                let _ = v.deposit(a);
            }
            Op::Redeem(s) => {
                let _ = v.redeem(s);
            }
            Op::Donate(a) => v.donate(a),
        }
    }
    v.state()
}

#[test]
fn reference_invariant_fails_on_flawed() {
    // Deposit enough to hold shares, then redeem an amount whose fair share
    // count is fractional: the flawed rounding under-burns and the share
    // price falls below the seed.
    let ops = vec![Op::Deposit(1_000), Op::Redeem(3)];
    let s = state_after_flawed(&ops);
    assert!(
        !invariant(&s),
        "reference invariant should break on the flawed vault: {s:?}"
    );
}

#[test]
fn reference_invariant_holds_on_fixed() {
    let ops = vec![Op::Deposit(1_000), Op::Redeem(3)];
    let s = state_after_fixed(&ops);
    assert!(
        invariant(&s),
        "reference invariant must hold on fixed: {s:?}"
    );

    // And on thousands more random-ish sequences, now including large
    // deposits, large donations and large redemptions.
    for seed in 0..2_000u64 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let n = 4 + (next() % 30) as usize;
        let ops: Vec<Op> = (0..n)
            .map(|_| match next() % 3 {
                0 => Op::Deposit(next() % 1_000_000 + 1),
                1 => Op::Redeem(next() % 1_000_000 + 1),
                _ => Op::Donate(next() % 10_000_000),
            })
            .collect();
        let s = state_after_fixed(&ops);
        assert!(
            invariant(&s),
            "reference invariant failed on fixed, {ops:?}: {s:?}"
        );
    }
}

/// Regression for the property this capstone used to ship: `withdrawn <=
/// deposited` is false on the FIXED vault as soon as an honest user redeems
/// yield from a donation. The invariant must not reject that user.
#[test]
fn honest_yield_sequence_is_not_an_exploit() {
    let ops = [Op::Deposit(1_000), Op::Donate(1_000_000), Op::Redeem(1_500)];
    let s = state_after_fixed(&ops);
    assert_eq!((s.deposited, s.withdrawn), (1_000, 1_500), "{s:?}");
    assert!(
        s.withdrawn > s.deposited,
        "the old property must be false on the fixed vault after yield"
    );
    assert!(
        invariant(&s),
        "a user earning yield must satisfy the share-value invariant: {s:?}"
    );
}
