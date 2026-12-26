# Guide: blind-audit workspace

Runnable companion to [04 · Advanced Security and Exploits, Part 4](../../04-advanced-security-and-exploits.md#part-4-audit-checklist). A **blind audit** is the same capstone as `04`'s, with the answers withheld: you are not told how many bugs a target has, from which class, or which `exploit_*` test fails. You find what you find and write it down, and a grader scores you.

It needs only [Rust](https://rustup.rs). The repo pins 1.95.0 in [`rust-toolchain.toml`](../../rust-toolchain.toml).

```bash
cd exercises/blind-audit
cargo test -p alpha -p beta -p gamma          # honest_* passes; exploit verdicts stay hidden
cargo run -p grader -- findings.example.toml  # score the (deliberately wrong) example
```

## The three targets

| Target | Crate | Style | What you audit |
| --- | --- | --- | --- |
| alpha | `alpha/` | native (guide 01) | a refund desk with an operator, a bank account and a recipient |
| beta | `beta/` | token/CPI (guide 03) | a staking pool that moves tokens through a Token-program CPI |
| gamma | `gamma/` | native (guide 01) | a counter program |

All three are written the same way: **there may be bugs, or there may be none.** You are not told how many, which classes, or which target (if any) is clean. Every target's hash list is padded to the same length, so the answer file does not reveal a count by its shape either.

## What you submit

Write `findings.toml`: one `[[finding]]` per thing you believe is a bug.

```toml
[[finding]]
target = "alpha"
function = "process_instruction"
class = "missing_signer"
impact = "Because this is a format example, the grader counts it as a false positive."
```

- `target` and `function`: names that appear in that target's source.
- `class`: one of the fixed list in guide 04 Part 1 (`missing_signer`, `missing_owner`, `type_cosplay`, `missing_relationship`, `pda_seed_collision`, `arbitrary_cpi`, `reinitialization`, `revival`, `duplicate_accounts`, `integer_overflow`, `rent_drain`, `sysvar_spoofing`, `oracle_manipulation`, `token2022_extension`, `upgrade_authority`, `rust_panic_compute`).
- `impact`: one sentence, in the guide's form: *"Because the program never checks ___, an attacker can ___."*

`findings.example.toml` is a format template with one deliberately wrong entry; running the grader on it scores `-1`.

## How scoring works

`cargo run -p grader -- findings.toml` reads your file and the salted-hash answer key (`answer-key.toml`). Each accepted finding is **+1**; each false positive is **-1**. The plain run prints your score, your accepted count and your false positives, but **not** the number of bugs that exist, so you cannot back out the answers from the delta. Add `--reveal` (instructor mode) to print the planted bugs per target and the missed total.

## The key is a speed bump, not a secret

The repository is public, so the key stores only `sha256(salt NUL target NUL function NUL class)` values. Every target's list is padded to the same length with random decoy entries: a decoy is not the hash of any real `(function, class)` pair, so it can never be scored, and the file does not say how many bugs a target has. Reading it tells you nothing at a glance.

It is **not** a secret. The salt is in the file and the answer space is a handful of public function names crossed with the fixed 16-class list, so a determined reader can brute-force it. The key keeps out casual peeking; it does not stop someone who wants the answer badly enough. That is deliberate: a public exercise cannot hide its answers, only avoid handing them over.

Regenerate the key with a fresh salt. The script recovers the real pairs from the existing key and the public source, so no plaintext answer file is committed:

```bash
python3 exercises/scripts/gen_answer_key.py --salt "$(openssl rand -hex 32)" --pad 6
```

## What CI proves

`exercises/scripts/check_blind.sh exercises/blind-audit` proves, for every target, that every planted bug is **exploitable** on that crate (its `exploit_*` attack succeeds) or that the target resists every attack. It asserts the verdict only; the per-attack test names live in `*/tests/blind.rs` and are not part of the scoring output. That is the same guarantee `check_capstone.sh` gives the guided capstones, minus the spoilers.

## Why blind audit

Guided capstones train each bug class with the answer in front of you. Real audits do not tell you how many findings to expect, or which. This workspace is the same code without that scaffolding: read the program, decide what is wrong, write it down, and take the score. Then read the `exploit_*` functions in `*/tests/blind.rs` — after you have submitted.
