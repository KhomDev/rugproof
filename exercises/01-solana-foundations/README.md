# Guide 01 workspace: Solana Foundations

Runnable practice for [01 · Solana Foundations](../../01-solana-foundations.md#exercises). It needs only [Rust](https://rustup.rs) (stable): no Solana CLI, no validator, no network.

The crates use a small pure-Rust model of the account model ([`starter/src/model.rs`](./starter/src/model.rs)): `Pubkey`, `AccountInfo` (key, owner, lamports, data, signer, writable, executable) and a subset of `ProgramError`. The checks you write are the same ones a real `solana_program` processor needs. The model just leaves out the parts that would need a validator. When you are ready for the real thing, the guide's native vault, Anchor port and LiteSVM exercises take it from there.

```bash
cd exercises/01-solana-foundations
cargo test -p starter            # your work: fails until you replace the todo!()s
cargo test -p starter l1_        # one level at a time
cargo test -p solutions          # reference answers: all green
cargo test -p capstone           # the capstone: exploit_* tests fail until you fix the bugs
cargo test -p capstone-solution  # the patched capstone: all green
```

The functions you edit are in `starter/src/lib.rs`. The full test suite is in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) and is also run against `solutions/`. `cargo test` from inside `starter/` or `solutions/` works too.

## Exercises (`starter/`)

| # | Function | You prove that… |
| --- | --- | --- |
| 1.1 | `rent_exempt_minimum` | you can compute rent exemption exactly (checked against mainnet values: 890,880 lamports for 0 bytes, 2,039,280 for a token account) |
| 1.2 | `can_modify` | only the owner program may debit or write an account, only if it is writable, and never an executable one |
| 1.3 | `require_signer` | a signer check is a one-liner you never forget |
| 2.1 | `next_account` | running out of accounts is an error, not a panic |
| 2.2 | `decode_counter_ix` | instruction data with any wrong length is rejected |
| 2.3 | `check_transition` | you know the runtime's rules: lamports conserved, foreign accounts only credited, read-only accounts untouched, owner changes only on zeroed data |
| 3.1 | `load_counter` | state is trusted only after the owner, length and discriminator checks |
| 3.2 | `process_instruction` | a whole native counter program (initialize / increment / close) validates everything before it writes, and a closed counter cannot be revived |

The suite in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) has 19 tests: unit tests, adversarial cases (attacker-owned look-alike accounts, unsigned authorities, close-to-self, overflow) and property tests. The strongest is an integration property: whatever accounts and bytes an attacker sends, your program never panics, never breaks a runtime rule from 2.3, and a failed instruction changes nothing.

## Task cards (`starter/`)

You edit functions in `starter/src/lib.rs`; the tests that grade them are in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs). The model types (`Pubkey`, `AccountInfo`, `ProgramError`) are in [`starter/src/model.rs`](./starter/src/model.rs). Do not edit that file, but read it first. There are 19 tests.

Every error the tests expect is a variant of `ProgramError`. When a card says "returns `X`", it means exactly `Err(ProgramError::X)`.

### How to work through the exercises

1. Open `starter/src/lib.rs`. Each function you write has a doc comment that starts with its number (for example `/// 1.1 ...`) and a body that is just `todo!("exercise: <name>")`. Replace the body. Keep the signature as it is, and do not edit anything under `tests/`.
2. Run **one exercise at a time**. The test names start with the exercise number, and `cargo test` treats the text after `-p starter` as a name filter: `cargo test -p starter l1_1` runs every test for exercise 1.1.
3. Read the failure before you change code:
   - `not yet implemented: exercise: <name>` means the stub is still there.
   - `assertion left == right failed` shows what your function returned (`left`) and what the test expected (`right`). The message after it (for example `ties return the first`) states the rule that was broken.
   - A `prop_*` test feeds random inputs. When it fails, proptest prints a *minimal* failing input. Trace your code by hand with exactly that input (or paste it into a scratch test). Failure seeds are saved in `*.proptest-regressions` files, which are git-ignored and safe to delete.
4. When one exercise is green, run the whole suite with `cargo test -p starter`. An exercise is done only when **its** tests and every `prop_*` test pass.
5. Look at `solutions/` only after you have a green attempt (or have been stuck for a while), and compare the approaches. Do not copy from it first: the point is to write the check yourself.

Each task card below follows the same pattern: **Goal**, **Concept**, **Edit**, **Rules** (what the tests check), **Run**, **Done when**, and collapsed **Hints** from a nudge to a bigger push.

### Level 1: the three checks every program needs

#### 1.1 `rent_exempt_minimum`
- **Goal:** compute the lamports an account with `data_len` bytes of data must hold to be rent exempt.
- **Concept:** an account below this balance is deleted by the runtime. The formula is in the doc comment, and the constants (`ACCOUNT_STORAGE_OVERHEAD`, `LAMPORTS_PER_BYTE_YEAR`, `EXEMPTION_THRESHOLD_YEARS`) are already defined above the function.
- **Edit:** the body of `rent_exempt_minimum(data_len: usize) -> Option<u64>`.
- **Rules:** `(128 + data_len) * 3480 * 2`, and `None` if any step overflows (the test passes `usize::MAX`). It must match mainnet: 0 bytes gives `890_880`, a token account (165 bytes) gives `2_039_280`, a mint (82 bytes) gives `1_461_600`.
- **Run:** `cargo test -p starter l1_1` and `cargo test -p starter prop_rent`
- **Done when:** `l1_1_rent_matches_mainnet_values` and `prop_rent_is_monotonic` pass.

<details>
<summary>Hints</summary>

1. The types differ (`usize` in, `u64` out). Decide where you convert, and make sure the conversion cannot silently truncate.
2. Every multiplication and addition is a place to overflow. Use the checked operations.
</details>

#### 1.2 `can_modify`
- **Goal:** answer "may this program debit lamports from, or write data to, this account?".
- **Concept:** the runtime only lets an account's **owner program** change its data or take lamports from it; the account must also be writable, and executable accounts are never modifiable.
- **Edit:** the body of `can_modify(program_id, account) -> bool`.
- **Rules:** `true` only when `account.owner == program_id`, `account.is_writable` is true and `account.executable` is false. Each of the three conditions has its own test case.
- **Run:** `cargo test -p starter l1_2`
- **Done when:** `l1_2_can_modify_matrix` passes.

<details>
<summary>Hints</summary>

1. It is one boolean expression with three terms.
2. Compare *owner* with `program_id`, not the account's own `key`.
</details>

#### 1.3 `require_signer`
- **Goal:** fail unless the account signed the transaction.
- **Concept:** the most common missing check in Solana programs. Knowing someone's public key proves nothing; only `is_signer` proves they approved.
- **Edit:** the body of `require_signer(account) -> Result<(), ProgramError>`.
- **Rules:** signer gives `Ok(())`. Otherwise `MissingRequiredSignature`.
- **Run:** `cargo test -p starter l1_3`
- **Done when:** `l1_3_require_signer` passes.

<details>
<summary>Hint</summary>

Nothing else about the account matters here: not its owner, not its lamports.
</details>

### Level 2: accounts and instruction data

#### 2.1 `next_account`
- **Goal:** take the next account from an iterator, and report an error when there is none.
- **Concept:** this is what `solana_program::account_info::next_account_info` does. Programs index into the account list with attacker-chosen lengths, and an out-of-bounds index would panic.
- **Edit:** the body of `next_account<'a, I>(iter: &mut I) -> Result<&'a AccountInfo, ProgramError>`.
- **Rules:** the accounts come back in order. When the iterator is exhausted, return `NotEnoughAccountKeys`.
- **Run:** `cargo test -p starter l2_1`
- **Done when:** `l2_1_next_account` passes.

<details>
<summary>Hint</summary>

`Iterator::next` already returns an `Option`. Turn the `None` case into the error.
</details>

#### 2.2 `decode_counter_ix`
- **Goal:** parse instruction bytes into a `CounterInstruction`, and never panic.
- **Edit:** the body of `decode_counter_ix(data) -> Result<CounterInstruction, ProgramError>`.
- **Input format:** byte 0 is the tag. `0` = `Initialize` (no payload). `1` = `Increment { by }`, followed by exactly 8 bytes (little-endian `u64`). `2` = `Close` (no payload).
- **Rules:** every other input is `InvalidInstructionData`: empty data, an unknown tag, a payload of the wrong length (too short **or too long**), and a payload on a tag that takes none (`[0, 0]`, `[2, 0]`).
- **Run:** `cargo test -p starter l2_2` and `cargo test -p starter prop_decode`
- **Done when:** `l2_2_decode_valid`, `l2_2_decode_adversarial` and `prop_decode_never_panics` pass.

<details>
<summary>Hints</summary>

1. If you match on the slice's shape rather than indexing into it, "wrong length" falls out of the pattern.
2. Converting a slice to `[u8; 8]` fails when the length is not 8.
</details>

#### 2.3 `check_transition`: the runtime's account rules
- **Goal:** play the Solana runtime. Given every account *before* and *after* a program ran, reject the transaction if any rule was broken.
- **Concept:** these are the invariants the real runtime enforces after each instruction. Knowing them tells you what a malicious program **cannot** do, so you know which checks your own program does not have to write.
- **Edit:** the body of `check_transition(program_id, before, after) -> Result<(), ProgramError>`.
- **Rules (the doc comment lists them; this is how the tests exercise them):**
  1. `before` and `after` must be the same accounts in the same order (compare the keys and the lengths), otherwise `InvalidAccountData`.
  2. Total lamports unchanged (minting or burning is a violation).
  3. An executable account must not change at all.
  4. A read-only account (`is_writable == false`) must not change at all, even if the program owns it.
  5. For an account **not owned** by `program_id`: data unchanged, owner unchanged, lamports may only go **up**.
  6. If an account's owner changes, its new data must be all zeroes.
  - A violation of rules 2 to 6 is `Err(ProgramError::RuntimeViolation("..."))`. The text is yours; the tests only match the variant.
  - A legal "close" must be accepted: the owner zeroes the data, moves its lamports to a writable account, and hands the account back to the System Program.
- **Run:** `cargo test -p starter l2_3`
- **Done when:** `l2_3_honest_transfer_is_allowed`, `l2_3_runtime_rules_reject_each_violation` and `l2_3_owner_can_close_by_zeroing_and_reassigning` pass. Later, `prop_program_obeys_runtime_rules` calls your `check_transition` after every instruction, so a bug here can show up as a failure in exercise 3.2.

<details>
<summary>Hints</summary>

1. Go through the rules one by one and write one `if` per rule. Each test case in `l2_3_runtime_rules_reject_each_violation` breaks exactly one rule, so you can read them in order.
2. Add up lamports in a type wide enough that the check itself cannot overflow.
3. Compare "before" fields with "after" fields. "Not owned by `program_id`" is judged on the **before** state.
</details>

### Level 3: a whole native program

#### 3.1 `load_counter`
- **Goal:** read a `Counter` from an account, trusting it only after three checks.
- **Concept:** an attacker can create an account with byte-identical data under **their own** program. Without an owner check you would trust a fake. The length and discriminator checks stop type confusion and short buffers.
- **Edit:** the body of `load_counter(program_id, account) -> Result<Counter, ProgramError>`. (`store_counter` below it is given.)
- **Rules, in this order:**
  1. owner is not `program_id`: `IncorrectProgramId`;
  2. data length is not exactly `COUNTER_LEN` (48): `InvalidAccountData`;
  3. the first 8 bytes are not `COUNTER_DISCRIMINATOR`: `InvalidAccountData`;
  4. otherwise deserialize the remaining bytes with Borsh.
- **Run:** `cargo test -p starter l3_1`
- **Done when:** `l3_1_load_counter_checks_owner_length_and_tag` passes.

<details>
<summary>Hints</summary>

1. Check the length before you slice, or the slice itself panics.
2. A deserialization failure is an `InvalidAccountData` too.
</details>

#### 3.2 `process_instruction`: the counter program
- **Goal:** implement the full program: `Initialize`, `Increment { by }` and `Close`, with every check in place, so that a failed instruction changes nothing.
- **Concept:** validate everything, then write. Reuse your earlier functions: `decode_counter_ix` (2.2), `require_signer` (1.3), `rent_exempt_minimum` (1.1), `load_counter` (3.1).
- **Edit:** the body of `process_instruction(program_id, accounts: &mut [AccountInfo], data) -> Result<(), ProgramError>`.
- **Accounts per instruction:**
  - `Initialize`: `[counter, authority]`. `Increment`: `[counter, authority]`. `Close`: `[counter, authority, destination]`.
  - Account 0 is always the counter. Account 1 is always the authority. For `Close`, account 2 receives the lamports.
- **Expected errors** (each is a test case; the combination is how the tests tell the attacks apart):

| Situation | Returns |
| --- | --- |
| bad instruction data | `InvalidInstructionData` |
| too few accounts for this instruction | `NotEnoughAccountKeys` |
| counter not owned by `program_id` | `IncorrectProgramId` |
| counter not writable | `AccountNotWritable` |
| authority did not sign | `MissingRequiredSignature` |
| `Initialize`: data length is not `COUNTER_LEN` | `InvalidAccountData` |
| `Initialize`: data is not all zeroes (already initialized) | `AccountAlreadyInitialized` |
| `Initialize`: lamports below the rent-exempt minimum | `AccountNotRentExempt` |
| `Increment`/`Close`: signer is not the stored authority | `InvalidAuthority` |
| `Increment`: counter would pass `u64::MAX` | `ArithmeticOverflow` |
| `Close`: destination is the counter itself | `InvalidAccountData` |
| `Close`: destination not writable | `AccountNotWritable` |

- **What each instruction does on success:**
  - `Initialize`: stores `Counter { authority, count: 0 }` using the given `store_counter`.
  - `Increment`: `count += by`.
  - `Close`: all of the counter's lamports go to the destination, the data is zeroed, and the owner is set back to `SYSTEM_PROGRAM_ID`. After that, someone refunding lamports to the closed address does **not** bring it back to life: the owner check in `load_counter` rejects it.
- **Run:** `cargo test -p starter l3_2` and `cargo test -p starter prop_`
- **Done when:** all six `l3_2_*` tests pass, plus `prop_program_obeys_runtime_rules` and `prop_counter_only_grows_and_only_for_alice`. The first of these throws random accounts and bytes at your program, and requires that it never panics, that `check_transition` accepts everything it did, and that every failed call leaves the accounts byte-for-byte unchanged.

<details>
<summary>Hints</summary>

1. Work in phases: decode, count accounts, check the counter's owner and writability, check the signer, then do the instruction-specific checks. Mutate accounts only in the last step.
2. `accounts[0]` and `accounts[1]` cannot be borrowed mutably and immutably at once. Split the slice, or finish reading one before writing the other.
3. If the property test fails with a short random input, look at what your code does with an empty account list or a one-account list.
4. Debug with a single unit test first (`l3_2_initialize_and_increment`), then the rejections, then the properties.
</details>

### Finished the starter?

Run `cargo test -p starter`. All 19 tests should pass. Then run `cargo test -p solutions` and compare with `solutions/src/lib.rs`.

## Capstone: the treasury (`capstone/`)

A tiny native program keeps a treasury and a state account that says who may withdraw from it. It compiles, the honest tests pass, and it can be drained. **There are two bugs.** They are the two most common missing checks in Solana programs.

1. Read [`capstone/src/lib.rs`](./capstone/src/lib.rs) like an auditor. For every account, ask who owns it, who signed it, and which line proves each.
2. Write the missing sentence for each bug.
3. Fix the file until `cargo test -p capstone` is green.
4. Compare with [`capstone-solution/src/lib.rs`](./capstone-solution/src/lib.rs). Each `// FIX` block there is one missing check.

### Task card

- **Goal:** the treasury compiles and its `honest_*` tests pass, but it contains **two planted bugs**. Find both, explain each in one sentence, and fix them.
- **Edit:** only [`capstone/src/lib.rs`](./capstone/src/lib.rs). Never edit `capstone/tests/capstone.rs`, and keep `capstone-solution/` closed until you have written your two sentences (step 2 above).
- **Where to look:** The function to read is `process_instruction`. For every account it uses, write down who owns it, who signed it, and the line that proves each.
- **What the tests do** ([`capstone/tests/capstone.rs`](./capstone/tests/capstone.rs)):

| Test | What it does |
| --- | --- |
| `honest_*` | normal use. These pass now and must **still pass** after your fix, so you cannot fix a bug by rejecting everything. |
| `exploit_unsigned_authority_cannot_withdraw` | one attacker names someone else as authority |
| `exploit_fake_state_from_attacker_program_is_rejected` | another attacker brings state she created herself |
| `exploit_prop_mallory_never_profits` | random combinations of real or fake state, whose key is named, and signed or unsigned: Mallory must never take a single lamport |

- **Run:**
  - `cargo test -p capstone`: the first run shows the honest tests passing and the exploit tests failing with `EXPLOIT SUCCEEDED: ...`. That message is the attack working.
  - `cargo test -p capstone exploit_`: only the attacker's moves.
  - `cargo test -p capstone -- --nocapture`: also print what the attack did.
- **Your two sentences:** write each bug as *"Because the program never checks ___, an attacker can ___."* If you can fill in both blanks, you understand the bug. If you can only say "the test fails", keep reading the code.
- **Done when:**
  1. `cargo test -p capstone` is entirely green: every `honest_*` and every `exploit_*` test passes, and the test file is unchanged (`git diff capstone/tests` is empty);
  2. your two sentences match the two `// FIX` blocks in `capstone-solution/src/lib.rs`. Each block there replaces the `// WAS:` line under it.
- **Do not** special-case the numbers or accounts the tests use. The `exploit_prop_*` test sends random sequences, so only a real fix passes it.

<details>
<summary>Hint 1</summary>

Run `cargo test -p capstone exploit_` and read the two test names. One attacker never signs anything. The other brings an account she created herself.
</details>

<details>
<summary>Hint 2 (names the bug classes)</summary>

Missing signer check (exercise 1.3) and missing owner check (exercise 3.1).
</details>
