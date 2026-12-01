# Find-it-with-an-invariant capstone

A capstone where you write the **invariant**, not the fix. There are two implementations of the same round share/asset vault behind one trait: `flawed` and `fixed`. They differ in one line of rounding in `redeem`. Reading them side by side will not tell you which is wrong at a glance: the bug only bites after many small redemptions.

It needs only [Rust](https://rustup.rs). The repo pins 1.95.0 in [`rust-toolchain.toml`](../../rust-toolchain.toml).

```bash
cd exercises/invariant
cargo test -p invariant              # fails until you write the invariant
cargo test -p solution -- --nocapture  # the reference answer (only after your attempt)
bash ../scripts/check_invariant.sh .  # what CI runs
```

## Your task

Write `invariant(&State) -> bool` in [`invariant/src/lib.rs`](./invariant/src/lib.rs). The harness applies random operation sequences (deposits, redemptions, donations) to each vault and requires **both**:

1. your invariant is **FALSE** on some sequence against the **flawed** vault (so `|_| true`, which never fails, is rejected), and
2. your invariant is **TRUE** on every sequence against the **fixed** vault (so `|_| false`, which always fails, is rejected).

That pair is the whole game: a real economic property of a correct vault that the flawed one violates under load.

## Why "write the invariant" is a fair ask

A rounding bug is not a typo you spot by reading; it is a property your code **claims** and then breaks over many operations. The invariant you write is the claim. The canonical one here is *"a user never withdraws more value than they deposited"*, which a correct vault guarantees for every sequence and the flawed one breaks once floor round-downs accumulate. Once you have stated it, the fix is trivial — but the skill is knowing what to state, and a failing sequence proves you stated a true one.

## Layout

```text
invariant/
├── model/      the Op/State types and the Vault trait both crates implement
├── flawed/     redeem burns floor(assets * S / A) shares: under-burns
├── fixed/      redeem burns ceil(assets * S / A) shares: correct
├── invariant/  YOUR crate: write `invariant(&State) -> bool`
└── solution/   the reference invariant (instructor), used to prove solvability
```

The `solution` crate is what `check_invariant.sh` uses to prove the task is solvable: its invariant fails on `flawed` and holds on `fixed`. A student never needs it.

## What CI proves

`exercises/scripts/check_invariant.sh` runs the reference invariant against both obligations, confirms `flawed` and `fixed` really diverge, and confirms the student crate fails until an invariant is written — the analogue of `check_capstone.sh`, but for a property instead of a fix.
