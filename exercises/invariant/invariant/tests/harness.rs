//! The grading harness. Two obligations, exactly as the task card states:
//! the student's `invariant` must be FALSE on some random sequence against the
//! FLAWED vault (so `|_| true` fails) and TRUE on many random sequences
//! against the FIXED vault (so `|_| false` fails). Neither alone is enough.
extern crate fixed;
extern crate flawed;
extern crate invariant as inv;

use fixed::FixedVault;
use flawed::FlawedVault;
use inv::run_and_check;
use model::{Op, State};

/// Deterministic operation sequences, plus random ones, drawn from a small set
/// so the harness stays fast and reproducible.
fn seed_ops() -> Vec<Vec<Op>> {
    // Hand-picked sequences: small and large redemptions, a donation that
    // raises the share price, and an honest user redeeming that yield.
    vec![
        vec![Op::Deposit(1_000), Op::Donate(50_000), Op::Redeem(300)],
        vec![Op::Deposit(1_000), Op::Redeem(3)],
        vec![Op::Deposit(1_000), Op::Donate(1_000_000), Op::Redeem(1_500)],
        (0..200).map(|_| Op::Redeem(1)).collect::<Vec<_>>(),
    ]
}

fn random_ops(seed: u64) -> Vec<Op> {
    // A tiny deterministic PRNG (xorshift) so a failure is reproducible.
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let n = 4 + (next() % 40) as usize;
    let mut ops = Vec::with_capacity(n);
    for _ in 0..n {
        ops.push(match next() % 3 {
            0 => Op::Deposit(next() % 1_000_000 + 1),
            1 => Op::Redeem(next() % 1_000_000 + 1),
            _ => Op::Donate(next() % 10_000_000),
        });
    }
    ops
}

/// Obligation 1: the invariant must FAIL on the flawed vault.
#[test]
fn invariant_catches_the_flawed_vault() {
    let mut found_break = None;
    for ops in seed_ops() {
        let mut v = FlawedVault::new(1_000_000, 500_000);
        let (state, ok) = run_and_check(&mut v, &ops);
        if !ok {
            found_break = Some(state);
            break;
        }
    }
    if found_break.is_none() {
        for seed in 0..10_000u64 {
            let ops = random_ops(seed);
            let mut v = FlawedVault::new(1_000_000, 500_000);
            let (state, ok) = run_and_check(&mut v, &ops);
            if !ok {
                found_break = Some(state);
                break;
            }
        }
    }
    assert!(
        found_break.is_some(),
        "the invariant never failed on the flawed vault: it does not catch the bug \
         (a trivially-true invariant like `|_| true` fails this test)"
    );
}

/// Obligation 2: the invariant must HOLD on the fixed vault, for the same
/// hand-picked sequences and thousands of random ones.
#[test]
fn invariant_holds_on_the_fixed_vault() {
    for ops in seed_ops() {
        let mut v = FixedVault::new(1_000_000, 500_000);
        let (state, ok) = run_and_check(&mut v, &ops);
        assert!(
            ok,
            "the invariant is violated on the FIXED vault after {ops:?}: {state:?} \
             (a trivially-false invariant like `|_| false` fails this test)"
        );
    }
    for seed in 0..10_000u64 {
        let ops = random_ops(seed);
        let mut v = FixedVault::new(1_000_000, 500_000);
        let (state, ok) = run_and_check(&mut v, &ops);
        assert!(
            ok,
            "invariant violated on FIXED vault after {ops:?}: {state:?}"
        );
    }
}

/// A direct check that the two vaults actually differ: many single redemptions
/// drain the flawed vault's assets faster than its shares.
#[test]
fn the_two_vaults_really_differ() {
    let mut flawed = FlawedVault::new(1_000_000, 500_000);
    let mut fixed = FixedVault::new(1_000_000, 500_000);
    let ops = seed_ops()[2].clone();
    let (fs, _) = run_and_check(&mut flawed, &ops);
    let (xs, _) = run_and_check(&mut fixed, &ops);
    assert_ne!(
        (fs.total_assets, fs.total_shares),
        (xs.total_assets, xs.total_shares),
        "the flawed and fixed vaults must diverge; if not, the capstone is broken"
    );
    let _ = (fs, xs) as (State, State);
}
