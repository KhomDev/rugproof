# Exercises

Every Rugproof guide has a graded **Exercises** section in the guide itself, with hints and answers in collapsible blocks. Each guide also has a **runnable Cargo workspace** in this folder: practice functions with a test suite, plus a **capstone** audit exercise. All you need is [Rust](https://rustup.rs). The repo pins 1.95.0 in [`rust-toolchain.toml`](../rust-toolchain.toml). Nothing here needs a validator, a wallet or a network connection, and nothing is ever deployed. On Windows, see [Windows setup](../README.md#windows-setup) if `cargo test` cannot find a linker (`link.exe` or `dlltool.exe`).

| Guide | Workspace | Exercises (tests) | Capstone: spot the bug, then fix it (tests) |
| --- | --- | --- | --- |
| 00 | [00-rust-fundamentals](./00-rust-fundamentals/README.md) | Lifetimes, overflow, errors, decoding, Borsh, discriminators, share math, `RefCell` (16) | **Points ledger**: <details><summary>bug classes</summary>wrapping arithmetic, truncating cast</details> (8) |
| 01 | [01-solana-foundations](./01-solana-foundations/README.md) | Rent, ownership, signers, the runtime's account rules, a native counter program (19) | **Treasury**: <details><summary>bug classes</summary>missing signer check, missing owner check</details> (8) |
| 02 | [02-anchor-deep-dive](./02-anchor-deep-dive/README.md) | Discriminators, `InitSpace`, `Account<T>` loading, PDAs and canonical bumps, `has_one`, a staking pool (19) | **Airdrop distributor**: <details><summary>bug classes</summary>non-canonical PDA bump, missing `has_one`</details> (8) |
| 03 | [03-solana-security-deep-dive](./03-solana-security-deep-dive/README.md) | Owner and duplicate checks, SPL Token transfer rules, arbitrary CPI, fake sysvars, re-init and revival, the audit checklist as code (17) | **Share vault**: <details><summary>bug classes</summary>arbitrary CPI, substituted token account</details> (7) |
| 04 | [04-advanced-security-and-exploits](./04-advanced-security-and-exploits/README.md) | TWAP and oracle checks, AMM math and slippage, vault inflation, flash-loan introspection, borrow limits, liquidation, rug anatomy and transaction-risk as code (28) | **Lending market**: <details><summary>bug classes</summary>spot-price oracle manipulation, limit ignores existing debt</details> (8 shared + 3 solution unit tests) |
| Blind | [blind-audit](./blind-audit/README.md) | Find the bugs with no count, class or test name given: a refund desk, a staking pool and a counter, graded from `findings.toml` (hidden verdict tests) | Blind mode: the same targets, scored by the salted-hash grader (+1 true, −1 false positive) |
| Diff | [diff-audit](./diff-audit/README.md) | Review a **change**: a vault that ships with a known bug and three PR-style diffs against it (a refactor, a cleanup and a proposed fix) — decide which are safe, which add a bug, and whether the fix is complete. Shipped as real `.patch` files (6 review tests, run once per patch) | Diff review + fix review, graded by which test the patched code fails |
| Invariant | [invariant](./invariant/README.md) | Find a rounding bug by writing the **invariant**, not the fix: two vaults differ in one line; your property must fail on the flawed one and hold on the fixed one (3 harness tests) | Invariant capstone: `\|_\| true` and `\|_\| false` are both rejected; a reference invariant proves it solvable |

A **blind audit** row above (the `blind-audit/` workspace) is the same capstone format with the answer key withheld and salted: see [its README](./blind-audit/README.md).

**Optional real-execution track.** [`sbf/`](./sbf/README.md) runs real Solana transactions through the embedded Agave SVM (LiteSVM) — genuine transfers, fees, rent and signature checks — without a validator. It also builds four **native SBF programs** (a counter and a lamport vault, each in a flawed and a fixed build) with `cargo build-sbf` and runs their honest and exploit tests in LiteSVM. It is **opt-in**: it pulls in the Solana crates and builds a much larger tree, so the main path above still needs only Rust. This workspace has its own Rust pin (**1.97.1**, the MSRV of LiteSVM 0.18.3); the SBF `.so` builds run on Linux CI, and the README gives the exact Windows override for the host tests.

## Start here: how to do an exercise

Every exercise has a **task card**: a doc-comment block directly above its function in `starter/src/lib.rs` (the capstone's card is at the top of `capstone/src/lib.rs`). It gives the goal, the concept, what to implement, the rules the tests enforce (with the exact error each case must return), the command to run, what "done" means, and tiered hints. The card is the quickest way to see what a test wants without reading the whole test file.

1. Pick a guide and `cd exercises/0N-...`. Make sure `cargo test -p starter --no-run` compiles (see [Windows setup](../README.md#windows-setup) if the linker is missing).
2. Read the guide's section for the topic, then the task card above the exercise's function (for example 2.3 in `01-solana-foundations`).
3. Open `starter/src/lib.rs`, read the card above the exercise, and replace its `todo!()`. Do not edit `tests/` or `src/model.rs`.
4. Run just that exercise: `cargo test -p starter l2_3` (the test names start with the exercise number).
5. When it passes, run `cargo test -p starter` to include the property tests (`prop_*`), which try random and hostile inputs.
6. Compare with `solutions/` only **after** your attempt.
7. Finish with the capstone: `cargo test -p capstone` fails on purpose. Find the two bugs, write one sentence for each (*"Because the program never checks ___, an attacker can ___."*), fix them, and compare with `capstone-solution/`.

## How a workspace is laid out

```text
0N-guide-name/
├── starter/                 your work: todo!() stubs in src/lib.rs
│   ├── src/model.rs         account model (guides 01–04)
│   └── tests/exercises.rs   full suite (the #[test] functions are in this file)
├── solutions/               reference answers                  cargo test -p solutions
│   ├── src/model.rs         the same model
│   └── tests/exercises.rs   the same suite
├── capstone/                a deliberately flawed program      cargo test -p capstone
│   └── tests/capstone.rs    capstone tests (visible #[test] functions)
└── capstone-solution/       the same program, patched          cargo test -p capstone-solution
    └── tests/capstone.rs    the same capstone suite
```

`cargo test -p starter` (from the workspace folder) or `cargo test` from inside `starter/` runs that suite. The tests fail on unsolved `todo!()`s and pass on `solutions/`.

```bash
cd exercises/01-solana-foundations
cargo test -p starter l1_        # one level at a time
cargo test -p capstone exploit_  # just the attacker's moves
```

**Exercises.** The same unit, property-based, adversarial and integration tests run against `starter` and `solutions`. When `starter` is green, your answers hold up against the same attacks as the reference ones.

**Capstones.** Each capstone is a small toy program with two planted bugs from a well-documented class. Its test suite has two kinds of test:

- `honest_*`: normal use. These pass on both the flawed and the patched crate.
- `exploit_*`: the attacker's moves, run locally against the toy. Each one fails with `EXPLOIT SUCCEEDED: ...` on the flawed crate and passes once the bug is fixed.

Your job: read `capstone/src/lib.rs`, write down the missing sentence for each bug, patch the file until `cargo test -p capstone` is green, then compare with `capstone-solution/`. There, each `// FIX` block is one missing check, and `// WAS:` shows the line it replaced. The workspace README has two levels of hints.

CI proves each capstone does what it claims. The patched crate passes everything, the flawed crate passes every honest test, and **every single `exploit_*` test fails on the flawed crate** ([`scripts/check_capstone.sh`](./scripts/check_capstone.sh)).

## What the model is and isn't

Guides 01–04 teach real `solana_program` / Anchor / LiteSVM code. These workspaces teach the *checks* with a few dozen lines of pure-Rust model instead: `AccountInfo`, `TokenAccount`, a toy PDA curve, an AMM. That way they run anywhere in seconds and can't touch a real network. Every checked rule (runtime account rules, rent numbers, Anchor discriminators and error order, Token transfer rules) follows the real one. The model's limits are spelled out in each workspace README. When a guide asks you to build the real program, do that too.

Do not deploy deliberately broken examples. Only test against programs you wrote, or against public educational repos such as [sealevel-attacks](https://github.com/coral-xyz/sealevel-attacks).

## Maintainers

`starter/` (guides 01–04) and `capstone/` (all guides) are generated from `solutions/` and `capstone-solution/`. After editing a reference crate, run:

```bash
python3 exercises/scripts/sync_generated.py   # CI runs it with --check
```
