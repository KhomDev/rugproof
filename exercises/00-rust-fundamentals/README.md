# Guide 00 workspace: Rust Fundamentals

Runnable practice for [00 · Rust Fundamentals](../../00-rust-fundamentals.md#14-exercises). It needs only [Rust](https://rustup.rs) (stable).

```bash
cd exercises/00-rust-fundamentals
cargo test -p starter            # your work: fails until you replace the todo!()s
cargo test -p starter l1_        # only Level 1
cargo test -p solutions          # reference answers: all green
cargo test -p capstone           # the capstone: exploit_* tests fail until you fix the bugs
cargo test -p capstone-solution  # the patched capstone: all green
```

The exercises in `starter/` and `solutions/` (see [`starter/tests/exercises.rs`](./starter/tests/exercises.rs)) are described level by level in the guide's [section 14](../../00-rust-fundamentals.md#14-exercises). There are 16 tests: unit, property-based and adversarial.
The functions you edit are in `starter/src/lib.rs`. The full test suite is in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) and is also run against `solutions/`. `cargo test` from inside `starter/` or `solutions/` works too.

## Task cards

Every exercise has a **task card**: a doc-comment block directly above its function in [`starter/src/lib.rs`](./starter/src/lib.rs). It gives the goal, the concept, what to implement, the rules and exact error variants the tests check, the command to run, what "done" looks like, and tiered hints. Read the card, then write the function.

### How to work through the exercises

1. Open `starter/src/lib.rs`. Each function you write has a doc comment that starts with its number (for example `/// 1.1 ...`) and a body that is just `todo!("exercise: <name>")`. Replace the body. Keep the signature as it is, and do not edit anything under `tests/`.
2. Run **one exercise at a time**. The test names start with the exercise number, and `cargo test` treats the text after `-p starter` as a name filter: `cargo test -p starter l1_1` runs every test for exercise 1.1.
3. Read the failure before you change code:
   - `not yet implemented: exercise: <name>` means the stub is still there.
   - `assertion left == right failed` shows what your function returned (`left`) and what the test expected (`right`). The message after it (for example `ties return the first`) states the rule that was broken.
   - A `prop_*` test feeds random inputs. When it fails, proptest prints a *minimal* failing input. Trace your code by hand with exactly that input (or paste it into a scratch test). Failure seeds are saved in `*.proptest-regressions` files, which are git-ignored and safe to delete.
4. When one exercise is green, run the whole suite with `cargo test -p starter`. An exercise is done only when **its** tests and every `prop_*` test pass.
5. Look at `solutions/` only after you have a green attempt (or have been stuck for a while), and compare the approaches. Do not copy from it first: the point is to write the check yourself.

Each task card follows the same pattern: Goal, Concept, Implement, Rules (what the tests check), Run, Done when, and Hints from a nudge to a bigger push.

## Capstone: the points ledger (`capstone/`)

No Solana yet, just Rust. A points ledger supports minting, transfers with a flat fee, and batch payouts. It compiles, the honest tests pass, and a user holding 10 points can print 18 quintillion. **There are two bugs**, both from guide 00's Rust security section (section 13).

1. Go through section 13 (overflow, truncating casts, rounding, panics) line by line against [`capstone/src/lib.rs`](./capstone/src/lib.rs).
2. Write the missing sentence for each bug.
3. Fix the file until `cargo test -p capstone` is green.
4. Compare with [`capstone-solution/src/lib.rs`](./capstone-solution/src/lib.rs). Each `// FIX` block replaces the `// WAS:` line under it.

The capstone's task card (what to edit, what each test does, how to run them, and when you are done) is the comment at the top of [`capstone/src/lib.rs`](./capstone/src/lib.rs).

<details>
<summary>Hint 1</summary>

`overflow-checks = true` is on in this workspace. Look for arithmetic that opts out of it, and for conversions that cannot fail even when they should.
</details>

<details>
<summary>Hint 2 (names the bug classes)</summary>

`wrapping_add` used on user-controlled amounts, and a truncating `as u64` cast from `u128`.
</details>
