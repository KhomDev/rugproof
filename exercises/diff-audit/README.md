# Diff-audit and fix-review exercises

Runnable companion to [04 · Advanced Security, Part 4](../../04-advanced-security-and-exploits.md#part-4-audit-checklist). Every other exercise audits a whole program. These audit a **change**: a PR-style diff to a program that already ships with a weakness, or a proposed fix to it. Reading a diff is a different skill from reading a file, and most real reviews are of diffs.

It needs only [Rust](https://rustup.rs) and `git`. The repo pins 1.95.0 in [`rust-toolchain.toml`](../../rust-toolchain.toml).

```bash
cd exercises/diff-audit
bash ../scripts/check_diff_audit.sh .          # applies each patch, runs the tests, restores the base
```

## The base program

[`base/`](./base/src/lib.rs) is a small token vault. `deposit` and `withdraw` check the signer and the vault account. `withdraw` does **not** bind the destination token account: it never checks that account's mint or owner. [`base/tests/review.rs`](./base/tests/review.rs) encodes the honest behaviour plus four exploit tests. On the unpatched base, the honest tests and both signer tests pass, and two exploit tests fail (`to_foreign_token` and `to_wrong_mint_account`). Those two failures are the shipped bug.

## The changes

Each file under [`changes/`](./changes/) is a **real unified diff** to `base/src/lib.rs`. `git apply` accepts each one; the tests then run on the *patched* code. Apply it yourself:

```bash
cd exercises/diff-audit/base
git apply ../changes/03-partial-fix-owner-not-mint.patch
cargo test            # the remaining failure IS the finding
git apply -R ../changes/03-partial-fix-owner-not-mint.patch   # restore
```

| Change | What it is | Answer and what to find |
| --- | --- | --- |
| `01-safe-refactor.patch` | A refactor that moves the vault-mint check into a helper. | <details><summary>Answer</summary>**Safe.** Same checks, same order, same behaviour. The two destination-account exploit tests still fail exactly as on base; the review must not invent a new finding.</details> |
| `02-drops-withdraw-signer.patch` | Removes the withdraw signer check. | <details><summary>Answer</summary>**Bug.** `withdraw` no longer checks `user_signed`, so an unsigned withdrawal pays out. The unsigned-withdraw exploit test joins the two destination failures. Sentence: *"Because `withdraw` no longer checks `user_signed`, an attacker can withdraw the vault's tokens with no signature."*</details> |
| `03-partial-fix-owner-not-mint.patch` | Fixes the destination-account bug halfway. | <details><summary>Answer</summary>**Partial fix.** It adds the owner check, so the foreign-token exploit is rejected, but it never checks `user_token.mint`, so the same-owner, different-mint account is still paid. Only the wrong-mint test fails. Sentence: *"Because the fix checks `user_token.owner` but never `user_token.mint`, an attacker can still be paid in a token of a different mint."*</details> |

The point of `03` is that a **fix can be almost right**. Checking the owner is the obvious half; forgetting the mint is the half that lets a different asset out. A review that stops at "it now checks the owner" misses it.

## How to work through it

1. For each change, read **only the diff** first, not the whole file. What did it add, remove, or move?
2. Predict which check (if any) it dropped, added, or only half-added.
3. Apply it and run `cargo test`. Compare the failures with the base's two: a new failure is a regression, a remaining one is an unfinished fix, and an unchanged set is a safe diff.
4. Write the missing sentence for the buggy ones in the guide's form: *"Because the program never checks ___, an attacker can ___."*

`../scripts/check_diff_audit.sh` is what CI runs: the base has two failing exploit tests, `01` keeps exactly that set, `02` adds the unsigned-withdraw failure, and `03` leaves exactly the wrong-mint failure. If a "buggy" patch ever stops failing its test, the finding is gone.
