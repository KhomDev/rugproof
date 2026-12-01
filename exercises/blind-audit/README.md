# Guide: blind-audit workspace

Runnable companion to [04 · Advanced Security and Exploits, Part 4](../../04-advanced-security-and-exploits.md#part-4-audit-checklist). A **blind audit** is the same capstone as `04`'s, with the answers withheld: you are not told how many bugs a target has, from which class, or which `exploit_*` test fails. You find what you find and write it down, and a grader scores you.

It needs only [Rust](https://rustup.rs). The repo pins 1.95.0 in [`rust-toolchain.toml`](../../rust-toolchain.toml).

```bash
cd exercises/blind-audit
cargo test -p alpha -p beta -p gamma          # honest_* passes; exploit verdicts stay hidden
cargo run -p grader -- findings.example.toml  # score your findings
```

## The three targets

| Target | Crate | Style | What you audit |
| --- | --- | --- | --- |
| alpha | `alpha/` | native (guide 01) | a treasury with a `Withdraw` that moves lamports |
| beta | `beta/` | token/CPI (guide 03) | a 1:1 share vault that deposits through a Token CPI |
| gamma | `gamma/` | native (guide 01) | a counter program |

At least one target has **zero** bugs. A student who reports nothing on a clean target scores full marks on it; inventing a finding there is a false positive. You are not told which target is which.

## What you submit

Write `findings.toml`: one `[[finding]]` per thing you believe is a bug.

```toml
[[finding]]
target = "alpha"
function = "process_instruction"
class = "missing_signer"
impact = "Because Withdraw compares the stored authority key but never checks is_signer, anyone can name the authority and drain the treasury."
```

- `target` and `function`: names that appear in that target's source.
- `class`: one of the fixed list in guide 04 Part 1 (`missing_signer`, `missing_owner`, `type_cosplay`, `missing_relationship`, `pda_seed_collision`, `arbitrary_cpi`, `reinitialization`, `revival`, `duplicate_accounts`, `integer_overflow`, `rent_drain`, `sysvar_spoofing`, `oracle_manipulation`, `token2022_extension`, `upgrade_authority`, `rust_panic_compute`).
- `impact`: one sentence, in the guide's form: *"Because the program never checks ___, an attacker can ___."*

`findings.example.toml` is a template with one correct example.

## How scoring works

`cargo run -p grader -- findings.toml` reads your file and the **salted-hash** answer key (`answer-key.toml`). Each accepted finding is **+1**; each false positive is **-1**. The plain run prints your score, your accepted count and your false positives, but **not** which bugs you missed, so you cannot back out the answers from the delta. Add `--reveal` (instructor mode) to print the planted bugs per target and the missed total.

Because the repository is public, the key holds only `sha256(salt NUL target NUL function NUL class)` values: reading it tells you nothing about which bugs exist or how many. The classes are a fixed public list, so the grader can still check any answer by recomputing the hash — and, with `--reveal`, reconstruct the missed pairs by enumerating that list. Regenerate the key with a fresh salt from a scratch directory (never commit the salt):

```bash
python3 exercises/scripts/gen_answer_key.py --salt "$(openssl rand -hex 32)"
```

## What CI proves

`exercises/scripts/check_blind.sh exercises/blind-audit` proves, for every target, that every planted bug is **exploitable** on that crate (its `exploit_*` attack succeeds) and that the **clean** target resists all of them. That is the same guarantee `check_capstone.sh` gives the guided capstones, minus the spoilers: the exploit test names live in the test file, but the student only ever sees `check_exploits` return a verdict.

## Why blind audit

Guided capstones train each bug class with the answer in front of you. Real audits do not tell you how many findings to expect, or which. This workspace is the same code without that scaffolding: read the program, decide what is wrong, write it down, and take the score. Then read the `exploit_*` functions in `*/tests/blind.rs` — after you have submitted.
