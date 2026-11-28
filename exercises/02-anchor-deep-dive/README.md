# Guide 02 workspace: Anchor Deep-Dive

Runnable practice for [02 · Anchor Deep-Dive](../../02-anchor-deep-dive.md#exercises). It needs only [Rust](https://rustup.rs) (stable): no Anchor CLI, no validator.

Each exercise writes out, in plain Rust, a check that an Anchor macro generates for you. You see exactly what `Account<'info, T>`, `#[derive(InitSpace)]`, `has_one`, `seeds` + `bump` and `Signer` do, and what happens when one is missing. The model is in [`starter/src/model.rs`](./starter/src/model.rs), and SHA-256 and PDA helpers are in [`starter/src/pda_base.rs`](./starter/src/pda_base.rs).

> **Toy curve.** Discriminators use real SHA-256: `sighash("global", "initialize")` gives Anchor's real bytes. PDA derivation uses the real hash input order and the real bump search, but the on-curve test is a stand-in that rejects about half of all hashes, like the real ed25519 check. So addresses differ from mainnet. The logic is the same.

```bash
cd exercises/02-anchor-deep-dive
cargo test -p starter            # your work
cargo test -p solutions          # reference answers
cargo test -p capstone           # exploit_* tests fail until you fix the bugs
cargo test -p capstone-solution
```

The functions you edit are in `starter/src/lib.rs`. The full test suite is in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) and is also run against `solutions/`. `cargo test` from inside `starter/` or `solutions/` works too.

## Exercises (`starter/`)

| # | Function | Anchor feature it re-implements |
| --- | --- | --- |
| 1.1 | `sighash` | instruction and account discriminators (`sha256("namespace:name")[..8]`) |
| 1.2 | `field_space`, `account_space` | `#[derive(InitSpace)]` / `space = ...` (checked against real Borsh output) |
| 2.1 | `load_account` | `Account<'info, T>`: owner, then discriminator, then deserialize, with Anchor's error for each |
| 2.2 | `create_program_address`, `find_program_address` | PDAs, the canonical bump, seed limits |
| 2.3 | `check_seeds` | `seeds = [...], bump`: canonical bump only |
| 3.1 | `initialize_config` | `init` + `seeds` + `payer`, a fee cap, no re-init |
| 3.2 | `set_fee` | `has_one = admin`, `Signer`, `bump = config.bump` |
| 3.3 | `distribute`, `pending`, `stake`, `unstake` | the staking pool from the guide's exercises 2–8, MasterChef-style reward accounting |

The suite in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs) has 19 tests. One property test, `prop_pool_is_solvent`, runs random stake / unstake / distribute sequences and checks the pool never pays more rewards than it received. It caught a real 1-unit over-payment in the textbook "round everything down" version, which is why `reward_debt` rounds **up**. Read the doc comment on `pending`.

## Task cards (`starter/`)

You edit functions in `starter/src/lib.rs`; the tests that grade them are in [`starter/tests/exercises.rs`](./starter/tests/exercises.rs). The model types (`Pubkey`, `AccountInfo`, `AnchorError`) are in [`starter/src/model.rs`](./starter/src/model.rs), and the given helpers `sha256`, `is_on_curve` and the seed limits are in [`starter/src/pda_base.rs`](./starter/src/pda_base.rs). Do not edit those two files, but read them first. There are 19 tests.

Every error the tests expect is a variant of `AnchorError`. When a card says "returns `X`", it means exactly `Err(AnchorError::X)`. The comments in `model.rs` give the real Anchor error numbers.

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

### Level 1: discriminators and space

#### 1.1 `sighash`
- **Goal:** compute the 8-byte discriminator Anchor puts at the start of every instruction's data and every account's data.
- **Concept:** Anchor takes the first 8 bytes of the SHA-256 hash of `"<namespace>:<name>"`. The namespace is `global` for instructions and `account` for account types, so a `Config` account and a `Config` instruction get different tags.
- **Edit:** the body of `sighash(namespace, name) -> [u8; 8]`.
- **Rules:** `sighash("global", "initialize")` must be `[175, 175, 109, 31, 13, 152, 155, 237]` (the real bytes every Anchor `initialize` instruction starts with). Different names or namespaces give different results.
- **Run:** `cargo test -p starter l1_1`
- **Done when:** `l1_1_sighash_matches_anchor` passes.

<details>
<summary>Hints</summary>

1. You do not need to add a hashing crate: `pda_base.rs` already gives you a `sha256` function (it takes a slice of byte slices and hashes their concatenation).
2. Be exact about the separator between namespace and name.
</details>

#### 1.2 `field_space` and `account_space`
- **Goal:** calculate how many bytes to allocate for an account (the `space = ...` argument of `init`).
- **Concept:** `#[derive(InitSpace)]` sums the **maximum** Borsh size of each field. Under-allocating makes writes fail. Over-allocating wastes rent.
- **Edit:** **two** functions: `field_space(field: &Field) -> usize` and `account_space(fields: &[Field]) -> usize`.
- **Rules:**
  - fixed-size fields have their natural size (`Bool` 1 byte, `U16` 2, `U64` 8, `Pubkey` 32, and so on);
  - `String { max_len }` is a 4-byte length prefix plus `max_len` bytes;
  - `Vec { elem, max_len }` is a 4-byte prefix plus `max_len` times the size of `elem`;
  - `Option(inner)` is a 1-byte tag plus the size of `inner`;
  - `Array { elem, len }` has **no** prefix: `len` times the size of `elem`;
  - `account_space` is 8 (the discriminator) plus every field. `account_space(&[])` is `8`.
  - `field_space` is recursive: `Vec`, `Option` and `Array` contain other fields.
- **Run:** `cargo test -p starter l1_2`
- **Done when:** `l1_2_space_examples` and `l1_2_space_fits_real_serialization` pass. The second test serializes a maximum-size value with real Borsh and compares the length with your answer. That is how you know your table of sizes is right.

<details>
<summary>Hints</summary>

1. A `match` on the enum with one arm per variant is all it takes.
2. `Box<Field>` can be passed straight back into `field_space`.
</details>

### Level 2: loading accounts and PDAs

#### 2.1 `load_account`
- **Goal:** do what `Account<'info, T>` does when Anchor loads an account, and fail with Anchor's own error for each kind of problem.
- **Concept:** an account can be loaded safely only after all of these pass, in Anchor's order.
- **Edit:** the body of `load_account<T: AnchorAccount>(program_id, info) -> Result<T, AnchorError>`.
- **Rules, in this order:**
  1. `info.owner != *program_id`: `AccountOwnedByWrongProgram`;
  2. fewer than 8 bytes of data: `AccountDiscriminatorNotFound`;
  3. the first 8 bytes are not `T::discriminator()`: `AccountDiscriminatorMismatch`;
  4. Borsh cannot decode the rest: `AccountDidNotDeserialize`.
  - **Trailing bytes are fine** here (accounts are usually allocated bigger than their content). This is different from guide 00's `load`.
- **Run:** `cargo test -p starter l2_1` and `cargo test -p starter prop_load`
- **Done when:** `l2_1_load_account_happy_and_trailing_bytes`, `l2_1_load_account_rejects_in_anchor_order` and `prop_load_rejects_random_bytes` pass.

<details>
<summary>Hints</summary>

1. Look at which Borsh deserialization method keeps going when there are bytes left over, compared with the one that insists on consuming everything.
2. Check lengths before you slice.
</details>

#### 2.2 `create_program_address` and `find_program_address`
- **Goal:** derive a program-derived address (PDA) the way `Pubkey::create_program_address` and `Pubkey::find_program_address` do.
- **Concept:** a PDA is the SHA-256 of `seeds || [bump] || program_id || "ProgramDerivedAddress"`, accepted only if the result is **not** a valid ed25519 point (so no private key exists for it). `find_program_address` tries bump 255 downward and returns the first that works: the **canonical bump**.
- **Edit:** **two** functions: `create_program_address(seeds, bump, program_id)` and `find_program_address(seeds, program_id)`. `is_on_curve` (a toy curve, see the note above) and `PDA_MARKER` are given.
- **Rules:**
  - hash input order is exactly: each seed in order, then the bump byte, then the program id bytes, then `PDA_MARKER`;
  - if the hash is "on curve": `InvalidSeeds`;
  - a seed longer than 32 bytes: `MaxSeedLengthExceeded`. The bump is itself a seed, so at most **15** caller seeds are allowed: 16 seeds also fail with `MaxSeedLengthExceeded` (the test checks this through `find_program_address`);
  - `find_program_address` returns `(address, bump)` for the **highest** bump that works, and must pass a seed-limit error through instead of retrying other bumps;
  - the program id is part of the hash, so the same seeds under another program give another address.
- **Run:** `cargo test -p starter l2_2` and `cargo test -p starter prop_canonical`
- **Done when:** `l2_2_pda_is_deterministic_and_off_curve`, `l2_2_seed_limits` and `prop_canonical_bump_is_highest_valid` pass.

<details>
<summary>Hints</summary>

1. Build a `Vec<&[u8]>` of all the parts and pass it to `sha256`.
2. Check the seed limits first, so that an over-long seed fails the same way for every bump.
3. `find_program_address` is a loop over bumps that stops on success. Only one specific error means "try the next bump".
</details>

#### 2.3 `check_seeds`
- **Goal:** the `seeds = [...], bump` constraint: accept `key` only if it is the canonical PDA for `seeds`, and return the canonical bump so it can be stored.
- **Concept:** a seed set usually has **several** valid bumps, so several valid addresses. If a program accepts any of them, one user can create many "unique" accounts (this is the bug in the capstone). Only the highest bump may be accepted.
- **Edit:** the body of `check_seeds(seeds, key, program_id) -> Result<u8, AnchorError>`.
- **Rules:** if `key` is the canonical PDA, return `Ok(bump)`. For any other key, **including a valid PDA with a lower bump**, return `ConstraintSeeds`. If the address cannot be derived at all, that is `ConstraintSeeds` too.
- **Run:** `cargo test -p starter l2_3`
- **Done when:** `l2_3_check_seeds_requires_canonical_bump` passes.

<details>
<summary>Hints</summary>

1. You already wrote the function that returns the canonical address and bump. Compare against it.
2. Whatever error derivation returns, the caller of this constraint should see `ConstraintSeeds`.
</details>

### Level 3: instructions

#### 3.1 `initialize_config`
- **Goal:** write the `initialize` instruction that creates the program's `Config` account, with every check Anchor's `init` + `seeds` + `Signer` would add.
- **Concept:** the doc comment shows the Accounts struct you are re-implementing by hand. The most important check is that an already-initialized config **cannot** be initialized again: otherwise anyone could replace the admin.
- **Edit:** the body of `initialize_config(program_id, config: &mut AccountInfo, admin: &AccountInfo, fee_bps) -> Result<(), AnchorError>`.
- **Checks, in this order:**
  1. `admin.is_signer` is false: `ConstraintSigner`;
  2. `config.key` is not the canonical PDA of `[CONFIG_SEED]` (use 2.3): `ConstraintSeeds`;
  3. `config` is already in use, that is, not owned by the System Program, or already holds data (the doc comment says "non-empty data"): `AccountAlreadyInUse`;
  4. `fee_bps > MAX_FEE_BPS` (1000): `FeeTooHigh`.
- **On success:** assign `config` to `program_id` and write a `Config { admin: admin.key, fee_bps, bump }` into it, with the canonical bump found in step 2, padded to `CONFIG_SPACE` bytes (`account_bytes` is given).
- **On any error:** `config` must be exactly as it was.
- **Run:** `cargo test -p starter l3_1`
- **Done when:** `l3_1_initialize_config` and `l3_1_initialize_rejections_leave_state_unchanged` pass. A fee of exactly `MAX_FEE_BPS` must be accepted.

<details>
<summary>Hints</summary>

1. Do all four checks before you modify anything.
2. Step 3 has two ways to look "in use". The test re-initializes a live config, which is owned by the program and has data.
</details>

#### 3.2 `set_fee`
- **Goal:** let the admin change the fee, and nobody else.
- **Concept:** `has_one = admin` means the `admin` stored **inside** the config must be the account that signed. Being *a* signer is not being *the* admin. The `bump = config.bump` part re-derives the PDA with the stored bump to prove this is the real config account, not a look-alike.
- **Edit:** the body of `set_fee(program_id, config: &mut AccountInfo, admin: &AccountInfo, new_fee_bps) -> Result<(), AnchorError>`.
- **Checks, in this order:**
  1. load the config with your `load_account::<Config>` (exercise 2.1). Its errors pass through (for example a config owned by another program is `AccountOwnedByWrongProgram`);
  2. `admin.is_signer` is false: `ConstraintSigner`;
  3. the stored `admin` is not `admin.key`: `ConstraintHasOne`;
  4. `config.key` is not what the seeds `[CONFIG_SEED]` and the **stored** bump derive to: `ConstraintSeeds`;
  5. `new_fee_bps > MAX_FEE_BPS`: `FeeTooHigh`.
- **On success:** write the config back with the new fee, same size (`CONFIG_SPACE`). On any error, nothing changes.
- **Run:** `cargo test -p starter l3_2` and `cargo test -p starter prop_fee`
- **Done when:** `l3_2_set_fee_admin_only`, `l3_2_set_fee_rejects_lookalike_configs` and `prop_fee_cap_holds` pass.

<details>
<summary>Hints</summary>

1. Which function in 2.2 derives an address from a bump you already know?
2. The look-alike test has a real, correctly-owned `Config` at the wrong address, and an attacker-owned config naming the attacker as admin. Make sure each of them hits a different check.
</details>

#### 3.3 The staking pool: `distribute`, `pending`, `stake`, `unstake`
- **Goal:** MasterChef-style reward accounting for a pool where rewards are shared pro rata among stakers, without the pool ever paying out more than it received.
- **Concept:** instead of updating every user on each reward, the pool keeps one running number, `acc_reward_per_share` (rewards per staked token, scaled by `PRECISION`). A user's claim is `amount * acc / PRECISION - reward_debt`, where `reward_debt` is that product at the user's last update. Read the doc comment on `pending`: the rounding directions are the whole point. `reward_debt_for` (rounds **up**) is given.
- **Edit:** the bodies of four functions. No other code needs to change.
  - `distribute(pool, rewards)`: raise `acc_reward_per_share` by `rewards * PRECISION / total_staked`. If **nobody is staked**, add the rewards to `pool.undistributed` instead, and change nothing else. Arithmetic overflow is `MathOverflow`.
  - `pending(pool, user) -> Result<u64, _>`: `amount * acc_reward_per_share / PRECISION` (rounded **down**) minus `reward_debt`, never below zero. If the result does not fit in `u64`, `MathOverflow`.
  - `stake(pool, user, signer, amount) -> Result<u64, _>`: pays out the user's pending rewards (returns that number), then adds `amount` to `user.amount` and `pool.total_staked`, and resets `user.reward_debt` to `reward_debt_for(<the user's new amount>, pool.acc_reward_per_share)`.
  - `unstake(pool, user, signer, amount) -> Result<(u64, u64), _>`: same signer rules; returns `(rewards_paid, amount)`; reduces `user.amount` and `pool.total_staked` by `amount` and resets `reward_debt` the same way (with the user's new amount).
- **Checks for `stake` and `unstake`, in this order:** `signer.is_signer` is false: `ConstraintSigner`. `signer.key != user.owner`: `ConstraintHasOne`. For `unstake` only, `amount > user.amount`: `InsufficientStake`. Any overflow (for example `stake` of `u64::MAX` on top of existing stake): `MathOverflow`.
- **On any error:** `pool` and `user` must be exactly as before. Compute everything first and assign last.
- **Run:** `cargo test -p starter l3_3` and `cargo test -p starter prop_pool`
- **Done when:** `l3_3_rewards_split_pro_rata`, `l3_3_staking_rejections`, `l3_3_rewards_with_nobody_staked_are_parked` and `prop_pool_is_solvent` pass. The last one runs random stake, unstake and distribute sequences by two users and asserts that total rewards paid never exceed total rewards received, and that all staked tokens are returned.

<details>
<summary>Hints</summary>

1. Work the first test by hand: A stakes 100, B stakes 300, 400 rewards arrive. What should `acc_reward_per_share` be, and why does a late joiner (the test's third staker) get 0?
2. Why does the "nobody staked" case need its own branch? What would the division do?
3. If only `prop_pool_is_solvent` fails, the logic is right and the **rounding** is wrong somewhere. Re-read the doc comment on `pending`, and check which direction each function rounds.
</details>

### Finished the starter?

Run `cargo test -p starter`. All 19 tests should pass. Then run `cargo test -p solutions` and compare with `solutions/src/lib.rs`.

## Capstone: the airdrop distributor (`capstone/`)

Each wallet may claim a fixed airdrop once. A receipt PDA remembers the claim, and an admin can sweep what is left. The doc comments show the Accounts structs the author *meant* to write. The code is what actually runs. **There are two bugs.** One lets a single wallet drain the whole airdrop.

1. For each account, list the constraints the intended Accounts struct implies, then find the code that enforces each one.
2. Write the missing sentence for each bug.
3. Fix [`capstone/src/lib.rs`](./capstone/src/lib.rs) until `cargo test -p capstone` is green.
4. Compare with [`capstone-solution/src/lib.rs`](./capstone-solution/src/lib.rs).

### Task card

- **Goal:** the airdrop distributor compiles and its `honest_*` tests pass, but it contains **two planted bugs**. Find both, explain each in one sentence, and fix them.
- **Edit:** only [`capstone/src/lib.rs`](./capstone/src/lib.rs). Never edit `capstone/tests/capstone.rs`, and keep `capstone-solution/` closed until you have written your two sentences (step 2 above).
- **Where to look:** The doc comments above each function show the Accounts struct the author *meant* to write. The code below is what actually runs. For each constraint in the doc comment, find the line that enforces it.
- **What the tests do** ([`capstone/tests/capstone.rs`](./capstone/tests/capstone.rs)):

| Test | What it does |
| --- | --- |
| `honest_*` | normal use. These pass now and must **still pass** after your fix, so you cannot fix a bug by rejecting everything. |
| `exploit_non_canonical_bumps_do_not_allow_double_claims` | one wallet claims more than once |
| `exploit_non_admin_cannot_sweep` | someone who is not the admin sweeps the pool |
| `exploit_prop_one_share_per_wallet` | random claims: no wallet may ever receive more than one share |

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

How many different receipt addresses can one wallet produce if it chooses the `bump` argument itself? See exercise 2.3.
</details>

<details>
<summary>Hint 2 (names the bug classes)</summary>

A non-canonical PDA bump, and a missing `has_one`.
</details>
