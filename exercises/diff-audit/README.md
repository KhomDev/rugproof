# Diff-audit and fix-review exercises

Runnable companion to [04 · Advanced Security, Part 4](../../04-advanced-security-and-exploits.md#part-4-audit-checklist). Every other exercise audits a whole program. These audit a **change**: a PR-style diff to a clean program, or a proposed fix to a known bug. Reading a diff is a different skill from reading a file, and most real reviews are of diffs.

It needs only [Rust](https://rustup.rs) and `git`. The repo pins 1.95.0 in [`rust-toolchain.toml`](../../rust-toolchain.toml).

```bash
cd exercises/diff-audit
bash ../scripts/check_diff_audit.sh .          # applies each patch, runs the tests, restores the base
```

## The base program

[`base/`](./base/src/lib.rs) is a small, **correct** token vault: `deposit` and `withdraw` check the signer, the mint and the owner, and move funds with checked arithmetic. [`base/tests/review.rs`](./base/tests/review.rs) encodes that honest behaviour plus four exploit tests (unsigned deposit, unsigned withdraw, foreign token account, wrong-mint account). On the unpatched base, all six pass.

## The changes

Each file under [`changes/`](./changes/) is a **real unified diff** to `base/src/lib.rs`. `git apply` accepts each one; the tests then run on the *patched* code. Apply it yourself:

```bash
cd exercises/diff-audit/base
git apply ../changes/02-drops-withdraw-signer.patch
cargo test            # one test now fails: that failure IS the finding
git apply -R ../changes/02-drops-withdraw-signer.patch   # restore
```

| Change | Is the diff safe? | What to find |
| --- | --- | --- |
| `01-safe-refactor.patch` | **Safe.** A pure refactor: the checks move into helpers, same order, same behaviour. All tests stay green. | Nothing. The skill is saying "this one is fine" without inventing a finding. |
| `02-drops-withdraw-signer.patch` | **Bug.** It removes the signer check from `withdraw` only, so deposit's tests still pass and only a withdrawal without a signature drains the vault. | "Because `withdraw` no longer checks `user_signed`, an attacker can withdraw the vault's tokens with no signature." |
| `03-partial-fix-owner-not-mint.patch` | **Partial fix.** It adds the owner check to the destination account but not the mint, so a same-owner, different-mint token account is still paid out. The fix looks complete and is not. | "Because the fix checks `user_token.owner` but never `user_token.mint`, an attacker can still be paid in a token of a different mint." |

The point of `03` is that a **fix can be almost right**. Checking the owner is the obvious half; forgetting the mint is the half that lets a different asset out. A review that stops at "it now checks the owner" misses it.

## How to work through it

1. For each change, read **only the diff** first, not the whole file. What did it add, remove, or move?
2. Predict which check (if any) it dropped or only half-added.
3. Apply it and run `cargo test`. A failing exploit test is the proof; a green run on a "safe" diff is the other half of the skill.
4. Write the missing sentence for the buggy ones in the guide's form: *"Because the program never checks ___, an attacker can ___."*

`../scripts/check_diff_audit.sh` is what CI runs: the base crate passes, `01` stays green, and `02` and `03` each make the review tests fail. If a "buggy" patch ever stops failing a test, the finding is gone.
