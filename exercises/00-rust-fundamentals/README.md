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

## Task cards (`starter/`)

You edit functions in `starter/src/lib.rs`; the tests that grade them are in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs). The numbering follows the guide's [section 14](../../00-rust-fundamentals.md#14-exercises). The types you use (`Pubkey`, `Account`, `VaultError`, `VaultInstruction`, `Vault`, `Config`) are already defined in the same file, so read them first. There are 16 tests: 12 example tests and 4 property tests.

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

### Level 1: the basics

#### 1.1 `longest`: lifetimes
- **Goal:** return the longer of two string slices without copying either one.
- **Concept:** a returned reference must say which input it borrows from (a lifetime parameter); the signature already carries that.
- **Edit:** the body of `longest(a, b)`.
- **Rules:** longer by byte length (`str::len`). On a tie, return the **first** argument (`a`).
- **Run:** `cargo test -p starter l1_1`
- **Done when:** `l1_1_longest` passes.

<details>
<summary>Hints</summary>

1. The tie rule decides whether you compare with `>` or `>=`.
2. There is nothing to allocate: return `a` or `b` as it is.
</details>

#### 1.2 `total_lamports`: overflow
- **Goal:** add up the lamports of a list of accounts, and report failure instead of a wrong total if the sum does not fit in `u64`.
- **Concept:** `overflow-checks` can be switched off in release builds, and `wrapping_*` ignores it. Money math has to say explicitly what happens on overflow.
- **Edit:** the body of `total_lamports(accounts: &[Account]) -> Option<u64>`.
- **Rules:** empty slice gives `Some(0)`. A sum that fits gives `Some(sum)`. Any overflow gives `None` (for example `u64::MAX + 1`).
- **Run:** `cargo test -p starter l1_2`
- **Done when:** `l1_2_total_lamports` passes.

<details>
<summary>Hints</summary>

1. Look at the integer methods whose names start with `checked_`: they return an `Option`.
2. You want one `Option` for the whole list. Think about how a fold can stop at the first `None`.
</details>

#### 1.3 `transfer`: borrowing and errors
- **Goal:** move `amount` lamports from one account to another, and leave **both** accounts untouched if anything fails.
- **Concept:** validate first, write last. A half-applied transfer is how funds get created or destroyed.
- **Edit:** the body of `transfer(from, to, amount) -> Result<(), VaultError>`.
- **Rules:**
  - not enough lamports in `from`: `Err(VaultError::InsufficientFunds { have: <from's balance>, need: <amount> })`;
  - crediting `to` would overflow `u64`: `Err(VaultError::Overflow)`, and `from` must **not** have been debited;
  - success: `from` goes down and `to` goes up by exactly `amount`.
  - The error type's message text is also tested (`l1_3_error_messages`): it comes from `#[error(...)]` in the enum, which is already written.
- **Run:** `cargo test -p starter l1_3` (plus `cargo test -p starter prop_transfer` for the property test)
- **Done when:** `l1_3_transfer_ok_and_errors`, `l1_3_error_messages` and `prop_transfer_conserves` pass. The property test checks that the sum of both balances never changes, whatever the amounts.

<details>
<summary>Hints</summary>

1. Compute both new balances into local variables before you assign to either account.
2. Two different failure modes need two different `VaultError` variants. Check which error each test expects.
</details>

### Level 2: data in, data out

#### 2.1 `decode_instruction`: enums and matching
- **Goal:** turn raw instruction bytes into a `VaultInstruction`, rejecting anything malformed, and never panic.
- **Concept:** instruction data comes from an attacker. Decode it defensively.
- **Edit:** the body of `decode_instruction(data: &[u8]) -> Result<VaultInstruction, VaultError>`.
- **Input format:** byte 0 is the tag. Tag `0` = `Initialize` (no payload). Tag `1` = `Deposit { amount }`. Tag `2` = `Withdraw { amount }`. For tags 1 and 2 the payload is a **little-endian `u64`**, exactly 8 bytes.
- **Rules:** every malformed input returns `Err(VaultError::InvalidInstruction)`. That includes empty data, an unknown tag (`3`, `255`), a missing or short payload, **and extra trailing bytes** (`[0, 0]` is an error, and so is a 10-byte `Withdraw`).
- **Run:** `cargo test -p starter l2_1` and `cargo test -p starter prop_decode`
- **Done when:** `l2_1_decode_valid`, `l2_1_decode_adversarial` and `prop_decode_never_panics` pass (the last one throws random bytes of length 0 to 63 at the function).

<details>
<summary>Hints</summary>

1. Indexing with `data[0]` or `data[1..9]` panics on short input. Look for slice methods that return an `Option` or a `Result` instead.
2. Converting a slice into a `[u8; 8]` can fail, and that failure is exactly the "wrong length" case.
</details>

#### 2.2 `top_holders`: iterators
- **Goal:** return the owners of the `n` richest accounts, richest first.
- **Concept:** iterator adapters (filter, sort, take, map) instead of manual loops, and stable ordering.
- **Edit:** the body of `top_holders(accounts, n) -> Vec<Pubkey>`.
- **Rules:** accounts with `0` lamports are skipped. Ties keep **input order** (the test has two accounts with 5 lamports: the earlier one comes first). `n = 0` gives an empty vector. `n` larger than the number of eligible accounts returns all of them, with no panic.
- **Run:** `cargo test -p starter l2_2`
- **Done when:** `l2_2_top_holders` passes.

<details>
<summary>Hints</summary>

1. Which of the standard library's sort functions keeps equal elements in their original order?
2. Sorting descending is easiest with a key wrapper rather than by reversing afterwards (reversing would flip the order of ties).
</details>

#### 2.3 `borsh_len`: serialization
- **Goal:** return the exact number of bytes an `Account` takes when serialized with Borsh.
- **Concept:** Borsh is compact: fixed-size fields, no padding, no type tags. Predict the number first (the test comment gives you the layout), then make the function confirm it.
- **Edit:** the body of `borsh_len(account: &Account) -> usize`.
- **Rules:** the test expects `40` for any `Account` (32-byte `Pubkey` plus an 8-byte `u64`).
- **Run:** `cargo test -p starter l2_3`
- **Done when:** `l2_3_borsh_len` passes.

<details>
<summary>Hints</summary>

1. `borsh` is already imported at the top of the file, and `Account` derives `BorshSerialize`.
2. Serializing into a `Vec<u8>` and measuring it cannot fail for in-memory writers.
</details>

### Level 3: the security-shaped ones

#### 3.1 `store` and `load`: traits, generics, type cosplay
- **Goal:** write a value as `DISCRIMINATOR` followed by its Borsh bytes, and read it back, refusing data of the wrong type.
- **Concept:** `Vault` and `Config` have the same shape (a `Pubkey` and a `u64`). Without an 8-byte tag in front, an attacker could pass a `Config` account where a `Vault` is expected ("type cosplay").
- **Edit:** the bodies of **two** functions: `store<T>(value: &T) -> Vec<u8>` and `load<T>(data: &[u8]) -> Result<T, VaultError>`.
- **Rules:**
  - `store` output starts with `T::DISCRIMINATOR` (8 bytes), then the Borsh bytes: 48 bytes for a `Vault`.
  - `load` of data that is too short (including empty) or has a different tag gives `Err(VaultError::WrongAccountType)`.
  - `load` of data with **extra trailing bytes** must also be an error (the test only checks `is_err()`).
  - Random bytes that do not start with `b"vault___"` must always give `WrongAccountType` (`prop_load_rejects_random_bytes`).
- **Run:** `cargo test -p starter l3_1` and `cargo test -p starter prop_load`
- **Done when:** `l3_1_store_load_roundtrip`, `l3_1_type_cosplay_is_rejected` and `prop_load_rejects_random_bytes` pass.

<details>
<summary>Hints</summary>

1. `T::DISCRIMINATOR` is an associated constant, available because `T: Discriminator`.
2. Check the length before you slice, then check the tag, then deserialize. Which Borsh deserialization function refuses leftover bytes?
</details>

#### 3.2 `deposit_shares` and `withdraw_assets`: share math
- **Goal:** compute the shares minted for a deposit and the assets paid for burning shares, so that the vault can never be drained by rounding.
- **Concept:** rounding always goes **against the user** and in favour of the vault; use `u128` for intermediate products so they cannot overflow.
- **Edit:** the bodies of `deposit_shares(amount, total_assets, total_shares) -> Option<u64>` and `withdraw_assets(shares, total_assets, total_shares) -> Option<u64>`.
- **Rules (from the tests):**
  - first deposit (no shares exist yet, `total_shares == 0`): 1:1, so `deposit_shares(100, 0, 0) == Some(100)`;
  - otherwise `shares = amount * total_shares / total_assets`, rounded **down** (`deposit_shares(10, 30, 10) == Some(3)`);
  - `withdraw_assets(3, 31, 10) == Some(9)` (9.3 rounded down), and `withdraw_assets(11, 100, 10) == None` (you cannot burn more shares than exist);
  - `deposit_shares(1, 0, 5) == None`: shares exist but the vault holds no assets, which is a division by zero. Dividing by zero in `withdraw_assets` (no shares exist) is `None` as well;
  - a result above `u64::MAX` is `None` (`deposit_shares(u64::MAX, 1, u64::MAX)`).
- **Run:** `cargo test -p starter l3_2` and `cargo test -p starter prop_no_free_money`
- **Done when:** `l3_2_share_math_examples` and `prop_no_free_money` pass. The property test deposits, then withdraws the shares it got, and asserts you never get back **more** than you put in.

<details>
<summary>Hints</summary>

1. Integer division in Rust already rounds toward zero, which is "down" for unsigned numbers. You only have to avoid overflow in the multiplication.
2. Convert back with a conversion that reports failure instead of truncating.
</details>

#### 3.3 `move_lamports`: `RefCell` and duplicate accounts
- **Goal:** move `amount` between two `RefCell<u64>` cells, with an error (not a panic) when the two arguments are the **same** cell or when a cell is already borrowed elsewhere.
- **Concept:** Solana lets a caller pass the same account twice, and `RefCell` panics on a double mutable borrow. Both have to be turned into ordinary errors.
- **Edit:** the body of `move_lamports(from, to, amount) -> Result<(), VaultError>`.
- **Rules:**
  - `from` and `to` are the same cell: `Err(VaultError::DuplicateAccount)`, and nothing changes;
  - either cell is currently borrowed by someone else: return **some** `Err` (the test only checks `is_err()`), and nothing changes;
  - insufficient funds or overflow: return an error and leave both cells as they were;
  - success: `from` is reduced and `to` is increased by `amount`.
- **Run:** `cargo test -p starter l3_3`
- **Done when:** `l3_3_move_lamports` passes.

<details>
<summary>Hints</summary>

1. Two `&RefCell`s can be compared by address. Do that check before you borrow anything.
2. `RefCell` has borrow methods that return a `Result` instead of panicking.
3. As in 1.3, compute new values first and write them only when everything succeeded.
</details>

### Finished the starter?

Run `cargo test -p starter`. All 16 tests should pass. Then run `cargo test -p solutions` (it should pass as well) and compare your code with `solutions/src/lib.rs`.

## Capstone: the points ledger (`capstone/`)

No Solana yet, just Rust. A points ledger supports minting, transfers with a flat fee, and batch payouts. It compiles, the honest tests pass, and a user holding 10 points can print 18 quintillion. **There are two bugs**, both from guide 00's Rust security section (section 13).

1. Go through section 13 (overflow, truncating casts, rounding, panics) line by line against [`capstone/src/lib.rs`](./capstone/src/lib.rs).
2. Write the missing sentence for each bug.
3. Fix the file until `cargo test -p capstone` is green.
4. Compare with [`capstone-solution/src/lib.rs`](./capstone-solution/src/lib.rs). Each `// FIX` block replaces the `// WAS:` line under it.

### Task card

- **Goal:** the points ledger compiles and its `honest_*` tests pass, but it contains **two planted bugs**. Find both, explain each in one sentence, and fix them.
- **Edit:** only [`capstone/src/lib.rs`](./capstone/src/lib.rs). Never edit `capstone/tests/capstone.rs`, and keep `capstone-solution/` closed until you have written your two sentences (step 2 above).
- **Where to look:** Read every function that changes a balance. The invariant in the comment above `Ledger` (the sum of all balances always equals `total_supply`) is what an attacker has to break.
- **What the tests do** ([`capstone/tests/capstone.rs`](./capstone/tests/capstone.rs)):

| Test | What it does |
| --- | --- |
| `honest_*` | normal use. These pass now and must **still pass** after your fix, so you cannot fix a bug by rejecting everything. |
| `exploit_wrapping_fee_cannot_print_points` | an attacker with a balance of 10 points makes one transfer |
| `exploit_truncated_batch_total_is_rejected` | an attacker pays out one batch to two accounts she controls |
| `exploit_prop_supply_conserved` | random amounts: the sum of all balances must always equal `total_supply` |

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

`overflow-checks = true` is on in this workspace. Look for arithmetic that opts out of it, and for conversions that cannot fail even when they should.
</details>

<details>
<summary>Hint 2 (names the bug classes)</summary>

`wrapping_add` used on user-controlled amounts, and a truncating `as u64` cast from `u128`.
</details>
