# Guide 03 workspace: Solana Security Deep-Dive

Runnable practice for [03 · Solana Security Deep-Dive](../../03-solana-security-deep-dive.md#exercises). It needs only [Rust](https://rustup.rs) (stable).

The guide's runtime and SPL Token invariants are written here as code. The model ([`starter/src/model.rs`](./starter/src/model.rs)) adds SPL Token `Mint` / `TokenAccount` state and stand-in program and sysvar ids. These are toy byte values, not the real base58 keys.

```bash
cd exercises/03-solana-security-deep-dive
cargo test -p starter            # your work
cargo test -p solutions          # reference answers
cargo test -p capstone           # exploit_* tests fail until you fix the bugs
cargo test -p capstone-solution
```

The functions you edit are in `starter/src/lib.rs`. The full test suite is in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) and is also run against `solutions/`. `cargo test` from inside `starter/` or `solutions/` works too.

## Exercises (`starter/`)

| # | Function | Invariant |
| --- | --- | --- |
| 1.1 | `check_owner` | trust account data only from the expected owner program |
| 1.2 | `check_distinct` | duplicate mutable accounts are rejected |
| 1.3 | `fee_amount` | fees round in the protocol's favour, and the u128 math cannot overflow |
| 2.1 | `validate_token_account` | right mint, right owner, not frozen |
| 2.2 | `transfer_checked` | the Token program's own rules: mint and decimals, frozen, owner or delegate within allowance |
| 2.3 | `check_cpi_program` | no arbitrary CPI: the target is pinned and executable |
| 3.1 | `check_sysvar` | sysvars are checked by key, never by contents (the fake-sysvar class) |
| 3.2 | `initialize_vault`, `close_account` | one-time init, safe close, no revival |
| 3.3 | `audit` | the audit checklist as code: given how a handler uses each account, list every missing check |

The suite in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) has 17 tests. They include an integration property where random transfers between three accounts by random signers must conserve supply and keep a delegate inside its allowance.

## Task cards (`starter/`)

You edit functions in `starter/src/lib.rs`; the tests that grade them are in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs). The model types (`Pubkey`, `AccountInfo`, `Mint`, `TokenAccount`, `SecurityError`) are in [`starter/src/model.rs`](./starter/src/model.rs). Do not edit that file, but read it first. Exercise 3.3 also uses the types `AccountUse`, `Role`, `Checks` and `Finding`, which are defined in `lib.rs` just above the function. There are 17 tests.

Every error the tests expect is a variant of `SecurityError`. When a card says "returns `X`", it means exactly `Err(SecurityError::X)`.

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

### Level 1: three small checks

#### 1.1 `check_owner`
- **Goal:** accept an account only if it is owned by the program you expect.
- **Concept:** data in an account is only as trustworthy as the program that owns it. An attacker can create an account with any bytes, but only under a program they control.
- **Edit:** the body of `check_owner(info, expected) -> Result<(), SecurityError>`.
- **Rules:** `info.owner == expected` gives `Ok(())`. Otherwise `IllegalOwner`.
- **Run:** `cargo test -p starter l1_1`
- **Done when:** `l1_1_check_owner` passes.

<details>
<summary>Hint</summary>

Compare the account's *owner* field. Its own `key` is a different thing.
</details>

#### 1.2 `check_distinct`
- **Goal:** reject an instruction in which the same account appears twice.
- **Concept:** if `from` and `to` are the same account, code that reads both balances first and writes them afterwards can double-count or destroy funds.
- **Edit:** the body of `check_distinct(keys: &[Pubkey]) -> Result<(), SecurityError>`.
- **Rules:** an empty list or all-different keys give `Ok(())`. Any key that appears twice (not only neighbours: `[A, B, A]`) gives `DuplicateAccount`.
- **Run:** `cargo test -p starter l1_2` and `cargo test -p starter prop_distinct`
- **Done when:** `l1_2_check_distinct` and `prop_distinct_matches_set_size` pass.

<details>
<summary>Hints</summary>

1. `Pubkey` implements `Ord`, `Eq` and `Hash`, so you can put keys in a set.
2. A set that ends up smaller than the list means a duplicate.
</details>

#### 1.3 `fee_amount`
- **Goal:** compute a fee in basis points, rounded **up**, without any possibility of overflow.
- **Concept:** if fees round down, small transfers can pay 0 fee, and an attacker can split a big trade into many dust trades. The protocol rounds in its own favour. 1 bps is 0.01%, so 10,000 bps is 100%.
- **Edit:** the body of `fee_amount(amount: u64, bps: u16) -> Result<u64, SecurityError>`.
- **Rules:** the result is `ceil(amount * bps / 10_000)`. `bps > 10_000` returns `InvalidArgument`. `fee_amount(u64::MAX, 10_000)` must be `u64::MAX`, not an overflow, and `fee_amount(1, 30)` is `1`, not `0`.
- **Run:** `cargo test -p starter l1_3` and `cargo test -p starter prop_fee`
- **Done when:** `l1_3_fee_rounds_up` and `prop_fee_bounds` pass. The property test checks the fee is never more than the amount, never less than the exact value, and less than one unit above it.

<details>
<summary>Hints</summary>

1. The product `amount * bps` can exceed `u64`. Which wider integer type is available?
2. There is a standard method for integer division that rounds up.
3. Because `bps <= 10_000`, the result always fits back into `u64`.
</details>

### Level 2: tokens and CPI

#### 2.1 `validate_token_account`
- **Goal:** check a token account before the instruction trusts it.
- **Concept:** an attacker can pass a token account for a different mint, or one belonging to somebody else, or a frozen one, and many programs forget to look.
- **Edit:** the body of `validate_token_account(acc, expected_mint, expected_owner) -> Result<(), SecurityError>`.
- **Rules:** wrong mint: `MintMismatch`. Wrong owner (the wallet in `acc.owner`, not the program owner): `OwnerMismatch`. Frozen: `AccountFrozen`. Check them in this order if several apply. A good account gives `Ok(())`.
- **Run:** `cargo test -p starter l2_1`
- **Done when:** `l2_1_validate_token_account` passes.

<details>
<summary>Hint</summary>

Each rule is one `if` with an early return of the error named above.
</details>

#### 2.2 `transfer_checked`
- **Goal:** implement an SPL Token `TransferChecked`, including delegates and allowances.
- **Concept:** this is the real Token program's decision procedure. Knowing it tells you what the Token program already enforces and what your program must still check.
- **Edit:** the body of `transfer_checked(from, to, authority, mint_key, mint, amount, decimals) -> Result<(), SecurityError>`. It takes the accounts by `&mut`.
- **Rules (each is a test case, with the error to return):**

| Situation | Returns |
| --- | --- |
| `from` or `to` is not a token account of `mint_key` | `MintMismatch` |
| `decimals` argument differs from `mint.decimals` | `MintDecimalsMismatch` |
| `from` or `to` is frozen | `AccountFrozen` |
| `authority` did not sign (even if it is the right key) | `MissingRequiredSignature` |
| `authority` is neither the owner of `from` nor its delegate | `OwnerOrDelegateRequired` |
| `authority` is the delegate and `amount` is above `delegated_amount` | `InsufficientFunds` |
| `from.amount < amount` | `InsufficientFunds` |
| `to.amount + amount` would overflow | `Overflow` |

- **On success:** `from.amount` goes down and `to.amount` up by `amount`. If the **delegate** moved the funds, `delegated_amount` goes down by `amount` too, and when it reaches `0` the `delegate` field becomes `None`. An owner moving funds does not touch the delegate.
- **On any error:** both accounts must be exactly as before (the test checks this).
- **Run:** `cargo test -p starter l2_2` and `cargo test -p starter prop_transfers`
- **Done when:** `l2_2_transfer_by_owner`, `l2_2_transfer_by_delegate_spends_allowance`, `l2_2_transfer_adversarial` and `prop_transfers_conserve_supply` pass. The property test makes random transfers between three accounts by random signers and checks that total supply is conserved and that a delegate never takes more than its allowance.

<details>
<summary>Hints</summary>

1. Do all the checks first, then do all the writes. The adversarial test compares both accounts with their previous state after each failure.
2. Work out who the caller is (owner, delegate or neither) before you deal with amounts.
3. Use checked arithmetic for the balances, and decide which error each failed operation maps to.
</details>

#### 2.3 `check_cpi_program`
- **Goal:** make sure a program you are about to call is one you intended.
- **Concept:** "arbitrary CPI": if the target program id comes from the caller, an attacker supplies a fake "token program" that reports success and moves nothing.
- **Edit:** the body of `check_cpi_program(program: &AccountInfo, allowed: &[Pubkey]) -> Result<(), SecurityError>`.
- **Rules:** `Ok(())` only if the account's key is in `allowed` **and** the account is executable. Anything else is `ArbitraryCpi`. The test checks the real token program id, the Token-2022 id, an attacker program, and a correct id on a non-executable account.
- **Run:** `cargo test -p starter l2_3`
- **Done when:** `l2_3_cpi_target_must_be_allowed_and_executable` passes.

<details>
<summary>Hint</summary>

The check is on the account's `key` (its address), not its `owner`.
</details>

### Level 3: sysvars, lifecycle and the audit

#### 3.1 `check_sysvar`
- **Goal:** accept a sysvar account only if it is at the expected address.
- **Concept:** old programs read the Instructions sysvar by deserializing whatever account was passed. An attacker passed a crafted account with the same layout (the Wormhole bug class). Sysvars are identified **by key, never by contents**.
- **Edit:** the body of `check_sysvar(info, expected) -> Result<(), SecurityError>`.
- **Rules:** `info.key == *expected` gives `Ok(())`. Otherwise `InvalidSysvar`. A fake with the same owner and the same bytes but a different key must be rejected.
- **Run:** `cargo test -p starter l3_1`
- **Done when:** `l3_1_sysvar_by_key_not_by_contents` passes.

<details>
<summary>Hint</summary>

Do not look at `data` or `owner`.
</details>

#### 3.2 `initialize_vault` and `close_account`
- **Goal:** write the two lifecycle operations safely: initialize exactly once, and close without leaving a revivable account.
- **Concept:** re-initialization lets a caller overwrite the authority of a live account. A closed account that is merely emptied can be "revived" by a later refund of rent. Old Anchor versions marked closed accounts with eight `0xFF` bytes (`CLOSED_ACCOUNT_DISCRIMINATOR`).
- **Edit:** **two** functions.
  - `initialize_vault(data: &mut [u8], authority: &Pubkey) -> Result<(), SecurityError>`. The data must be exactly `VAULT_LEN` bytes (40). Checks in this order:
    1. wrong length: `InvalidArgument`;
    2. starts with `CLOSED_ACCOUNT_DISCRIMINATOR`: `AccountClosed`;
    3. any other non-zero byte: `AlreadyInitialized`;
    4. all zero: write `VAULT_TAG` (8 bytes) then the authority's 32 bytes.
  - `close_account(acc, dest) -> Result<(), SecurityError>`. If `acc` and `dest` are the same account (same `key`), return `DuplicateAccount` and change nothing. Otherwise move **all** of `acc`'s lamports to `dest` (an overflow is `Overflow`, with nothing changed), zero `acc.data`, and set `acc.owner` to `SYSTEM_PROGRAM_ID`.
- **On any error:** the data or accounts must be unchanged.
- **Run:** `cargo test -p starter l3_2` and `cargo test -p starter prop_initialize`
- **Done when:** `l3_2_initialize_once`, `l3_2_close_account` and `prop_initialize_only_on_zeroed` pass. The property test gives `initialize_vault` random 40-byte buffers: it must succeed **only** for all-zero data, and must not modify the buffer when it fails.

<details>
<summary>Hints</summary>

1. The closed-account marker is a special case of "not all zero": the order of your checks decides which error you return.
2. In `close_account`, work out the new `dest` balance before you zero anything.
</details>

#### 3.3 `audit`: the audit checklist as code
- **Goal:** given a description of how an instruction handler uses each of its accounts and which checks it performs, list every missing check as a `Finding`.
- **Concept:** this is the checklist from the guide, turned into a function. It is the same list you use when you read a real program, and the capstone uses the same list.
- **Edit:** the body of `audit(accounts: &[AccountUse]) -> Vec<Finding>`. The data types are defined just above it. Each `AccountUse` has a `name`, a `role`, a `mutated` flag, and a `checks` struct of booleans.
- **Rules (the doc comment has the table):**

| If the account... | ...and this check is missing | Add finding |
| --- | --- | --- |
| role `Authority` | `signer` | `MissingSigner(name)` |
| role `State` | `owner` | `MissingOwnerCheck(name)` |
| role `TokenAccount` | `mint` | `MissingMintCheck(name)` |
| role `TokenAccount` | `token_owner` | `MissingTokenOwnerCheck(name)` |
| role `CpiProgram` | `key` | `ArbitraryCpi(name)` |
| role `Sysvar` | `key` | `FakeSysvar(name)` |
| `mutated` (any role) | `writable` | `NotWritable(name)` |
| two `mutated` accounts with the **same role** | neither has `distinct` | `PossibleDuplicate(first, second)`, in list order |

  - A `TokenAccount` can produce **two** findings (mint and token owner).
  - The result must be **sorted** (`Finding` derives `Ord`, so `.sort()` works).
  - A fully-checked handler gives an empty vector (that is `l3_3_audit_clean_handler`).
  - For the duplicate rule, think of every pair `(i, j)` with `i < j` in the order given. The test has `from` and `to` (both mutated token accounts, no `distinct`), but `vault` (role `State`) and `dest` (role `Other`) are different roles, so they are not a pair.
- **Run:** `cargo test -p starter l3_3`
- **Done when:** `l3_3_audit_clean_handler` and `l3_3_audit_finds_every_missing_check` pass.

<details>
<summary>Hints</summary>

1. One loop over the accounts for the per-account checks, and a separate nested loop (or index pairs) for the duplicate rule.
2. Write the expected findings for the second test on paper first. If you get the same eight findings by hand, the code is just typing.
</details>

### Finished the starter?

Run `cargo test -p starter`. All 17 tests should pass. Then run `cargo test -p solutions` and compare with `solutions/src/lib.rs`.

## Capstone: the share vault (`capstone/`)

Users deposit tokens into a vault through a Token-program CPI and get 1:1 shares. The tests deploy a fake "token program" (it returns success and moves nothing) into the local program registry, just as an attacker can deploy anything on a real cluster. **There are two bugs.** Together they let Mallory turn 50 tokens into Alice's 1,000.

1. Fill in guide 03's audit table for `deposit`. Exercise 3.3 is the same checklist.
2. Write the missing sentence for each bug.
3. Fix [`capstone/src/lib.rs`](./capstone/src/lib.rs) until `cargo test -p capstone` is green.
4. Compare with [`capstone-solution/src/lib.rs`](./capstone-solution/src/lib.rs).

### Task card

- **Goal:** the share vault compiles and its `honest_*` tests pass, but it contains **two planted bugs**. Find both, explain each in one sentence, and fix them.
- **Edit:** only [`capstone/src/lib.rs`](./capstone/src/lib.rs). Never edit `capstone/tests/capstone.rs`, and keep `capstone-solution/` closed until you have written your two sentences (step 2 above).
- **Where to look:** The function to read is `deposit`. Fill in exercise 3.3's audit table for it by hand (`role`, `mutated`, which checks exist), then compare it with what `audit` would report.
- **What the tests do** ([`capstone/tests/capstone.rs`](./capstone/tests/capstone.rs)):

| Test | What it does |
| --- | --- |
| `honest_*` | normal use. These pass now and must **still pass** after your fix, so you cannot fix a bug by rejecting everything. |
| `exploit_fake_token_program_mints_no_shares` | a CPI to a program of the attacker's choice |
| `exploit_substituted_vault_token_account_is_rejected` | an account substituted for the real vault account |
| `exploit_prop_vault_always_backed` | random sequences: every share must stay backed by real tokens |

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

Two of `deposit`'s inputs are chosen by the caller and never compared with anything the vault stored.
</details>

<details>
<summary>Hint 2 (names the bug classes)</summary>

Arbitrary CPI, and an unvalidated destination token account (account substitution).
</details>
