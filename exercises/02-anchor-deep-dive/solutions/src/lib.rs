//! Reference solutions for guide 02 (Anchor Deep-Dive).
//! Each exercise re-implements, in plain Rust, a check that an Anchor macro
//! generates for you, so you can see exactly what `Account<'info, T>`,
//! `has_one`, `seeds`/`bump`, `Signer` and `InitSpace` really do.

mod model;
pub use model::*;
mod pda_base;
pub use pda_base::*;

// ---------------------------------------------------------------- Level 1

/// 1.1 `sighash`
///
/// Goal: compute the 8-byte discriminator Anchor puts at the start of every instruction's data
/// and every account's data.
///
/// Concept: Anchor takes the first 8 bytes of the SHA-256 hash of `"<namespace>:<name>"`. The
/// namespace is `global` for instructions and `account` for account types, so a `Config` account
/// and a `Config` instruction get different tags.
///
/// Implement: the body of `sighash(namespace, name) -> [u8; 8]`.
///
/// Rules: `sighash("global", "initialize")` must be `[175, 175, 109, 31, 13, 152, 155, 237]` (the
/// real bytes every Anchor `initialize` instruction starts with). Different names or namespaces
/// give different results.
///
/// Run: `cargo test -p starter l1_1`
///
/// Done when: `l1_1_sighash_matches_anchor` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. You do not need to add a hashing crate: `pda_base.rs` already gives you a `sha256` function
///    (it takes a slice of byte slices and hashes their concatenation).
/// 2. Be exact about the separator between namespace and name.
pub fn sighash(namespace: &str, name: &str) -> [u8; 8] {
    let h = sha256(&[namespace.as_bytes(), b":", name.as_bytes()]);
    let mut out = [0u8; 8];
    out.copy_from_slice(&h[..8]);
    out
}

/// Field types for `#[derive(InitSpace)]`-style size calculation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    Bool,
    U8,
    U16,
    U32,
    U64,
    I64,
    U128,
    Pubkey,
    /// `#[max_len(n)] String`: n bytes of UTF-8.
    String {
        max_len: usize,
    },
    /// `#[max_len(n)] Vec<T>`.
    Vec {
        elem: Box<Field>,
        max_len: usize,
    },
    Option(Box<Field>),
    Array {
        elem: Box<Field>,
        len: usize,
    },
}

/// 1.2 `field_space` and `account_space`
///
/// Goal: calculate how many bytes to allocate for an account (the `space = ...` argument of
/// `init`).
///
/// Concept: `#[derive(InitSpace)]` sums the maximum Borsh size of each field. Under-allocating
/// makes writes fail. Over-allocating wastes rent.
///
/// Implement: two functions: `field_space(field: &Field) -> usize` and `account_space(fields:
/// &[Field]) -> usize`.
///
/// Rules:
///   - fixed-size fields have their natural size (`Bool` 1 byte, `U16` 2, `U64` 8, `Pubkey` 32,
///     and so on);
///   - `String { max_len }` is a 4-byte length prefix plus `max_len` bytes;
///   - `Vec { elem, max_len }` is a 4-byte prefix plus `max_len` times the size of `elem`;
///   - `Option(inner)` is a 1-byte tag plus the size of `inner`;
///   - `Array { elem, len }` has no prefix: `len` times the size of `elem`;
///   - `account_space` is 8 (the discriminator) plus every field. `account_space(&[])` is `8`.
///   - `field_space` is recursive: `Vec`, `Option` and `Array` contain other fields.
///
/// Run: `cargo test -p starter l1_2`
///
/// Done when: `l1_2_space_examples` and `l1_2_space_fits_real_serialization` pass. The second
/// test serializes a maximum-size value with real Borsh and compares the length with your answer.
/// That is how you know your table of sizes is right.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. A `match` on the enum with one arm per variant is all it takes.
/// 2. `Box<Field>` can be passed straight back into `field_space`.
pub fn field_space(field: &Field) -> usize {
    match field {
        Field::Bool | Field::U8 => 1,
        Field::U16 => 2,
        Field::U32 => 4,
        Field::U64 | Field::I64 => 8,
        Field::U128 => 16,
        Field::Pubkey => 32,
        Field::String { max_len } => 4 + max_len,
        Field::Vec { elem, max_len } => 4 + field_space(elem) * max_len,
        Field::Option(inner) => 1 + field_space(inner),
        Field::Array { elem, len } => field_space(elem) * len,
    }
}

/// 1.2 (cont.) The `space = ...` to pass to `init`: 8 discriminator bytes
/// plus every field.
pub fn account_space(fields: &[Field]) -> usize {
    8 + fields.iter().map(field_space).sum::<usize>()
}

// ---------------------------------------------------------------- Level 2

/// An `#[account]` type: Borsh data behind an 8-byte discriminator.
pub trait AnchorAccount: BorshSerialize + BorshDeserialize {
    const NAME: &'static str;
    fn discriminator() -> [u8; 8] {
        sighash("account", Self::NAME)
    }
}

/// Helper (given): the bytes Anchor writes for an `#[account]`, padded with
/// zeroes to `space`.
pub fn account_bytes<T: AnchorAccount>(value: &T, space: usize) -> Vec<u8> {
    let mut out = T::discriminator().to_vec();
    value.serialize(&mut out).expect("Vec writer cannot fail");
    assert!(out.len() <= space, "space too small for value");
    out.resize(space, 0);
    out
}

/// 2.1 `load_account`
///
/// Goal: do what `Account<'info, T>` does when Anchor loads an account, and fail with Anchor's
/// own error for each kind of problem.
///
/// Concept: an account can be loaded safely only after all of these pass, in Anchor's order.
///
/// Implement: the body of `load_account<T: AnchorAccount>(program_id, info) -> Result<T,
/// AnchorError>`.
///
/// Rules, in this order:
///   1. `info.owner != *program_id`: `AccountOwnedByWrongProgram`;
///   2. fewer than 8 bytes of data: `AccountDiscriminatorNotFound`;
///   3. the first 8 bytes are not `T::discriminator()`: `AccountDiscriminatorMismatch`;
///   4. Borsh cannot decode the rest: `AccountDidNotDeserialize`.
///   - Trailing bytes are fine here (accounts are usually allocated bigger than their content).
///     This is different from guide 00's `load`.
///
/// Run: `cargo test -p starter l2_1` and `cargo test -p starter prop_load`
///
/// Done when: `l2_1_load_account_happy_and_trailing_bytes`,
/// `l2_1_load_account_rejects_in_anchor_order` and `prop_load_rejects_random_bytes` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Look at which Borsh deserialization method keeps going when there are bytes left over,
///    compared with the one that insists on consuming everything.
/// 2. Check lengths before you slice.
pub fn load_account<T: AnchorAccount>(
    program_id: &Pubkey,
    info: &AccountInfo,
) -> Result<T, AnchorError> {
    if info.owner != *program_id {
        return Err(AnchorError::AccountOwnedByWrongProgram);
    }
    if info.data.len() < 8 {
        return Err(AnchorError::AccountDiscriminatorNotFound);
    }
    if info.data[..8] != T::discriminator() {
        return Err(AnchorError::AccountDiscriminatorMismatch);
    }
    T::deserialize(&mut &info.data[8..]).map_err(|_| AnchorError::AccountDidNotDeserialize)
}

/// 2.2 `create_program_address` and `find_program_address`
///
/// Goal: derive a program-derived address (PDA) the way `Pubkey::create_program_address` and
/// `Pubkey::find_program_address` do.
///
/// Concept: a PDA is the SHA-256 of `seeds || [bump] || program_id || "ProgramDerivedAddress"`,
/// accepted only if the result is not a valid ed25519 point (so no private key exists for it).
/// `find_program_address` tries bump 255 downward and returns the first that works: the canonical
/// bump.
///
/// Implement: two functions: `create_program_address(seeds, bump, program_id)` and
/// `find_program_address(seeds, program_id)`. `is_on_curve` (a toy curve, see `pda_base.rs`) and
/// `PDA_MARKER` are given.
///
/// Rules:
///   - hash input order is exactly: each seed in order, then the bump byte, then the program id
///     bytes, then `PDA_MARKER`;
///   - if the hash is "on curve": `InvalidSeeds`;
///   - a seed longer than 32 bytes: `MaxSeedLengthExceeded`. The bump is itself a seed, so at
///     most 15 caller seeds are allowed: 16 seeds also fail with `MaxSeedLengthExceeded` (the
///     test checks this through `find_program_address`);
///   - `find_program_address` returns `(address, bump)` for the highest bump that works, and must
///     pass a seed-limit error through instead of retrying other bumps;
///   - the program id is part of the hash, so the same seeds under another program give another
///     address.
///
/// Run: `cargo test -p starter l2_2` and `cargo test -p starter prop_canonical`
///
/// Done when: `l2_2_pda_is_deterministic_and_off_curve`, `l2_2_seed_limits` and
/// `prop_canonical_bump_is_highest_valid` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Build a `Vec<&[u8]>` of all the parts and pass it to `sha256`.
/// 2. Check the seed limits first, so that an over-long seed fails the same way for every bump.
/// 3. `find_program_address` is a loop over bumps that stops on success. Only one specific error
///    means "try the next bump".
pub fn create_program_address(
    seeds: &[&[u8]],
    bump: u8,
    program_id: &Pubkey,
) -> Result<Pubkey, AnchorError> {
    if seeds.len() >= MAX_SEEDS || seeds.iter().any(|s| s.len() > MAX_SEED_LEN) {
        return Err(AnchorError::MaxSeedLengthExceeded);
    }
    let bump = [bump];
    let mut parts: Vec<&[u8]> = seeds.to_vec();
    parts.push(&bump);
    parts.push(&program_id.0);
    parts.push(PDA_MARKER);
    let h = sha256(&parts);
    if is_on_curve(&h) {
        return Err(AnchorError::InvalidSeeds);
    }
    Ok(Pubkey(h))
}

/// 2.2 (cont.) `Pubkey::find_program_address`: try bumps 255, 254, ... 0 and
/// return the first off-curve address with its (canonical) bump.
pub fn find_program_address(
    seeds: &[&[u8]],
    program_id: &Pubkey,
) -> Result<(Pubkey, u8), AnchorError> {
    for bump in (0..=u8::MAX).rev() {
        match create_program_address(seeds, bump, program_id) {
            Ok(k) => return Ok((k, bump)),
            Err(AnchorError::InvalidSeeds) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(AnchorError::InvalidSeeds)
}

/// 2.3 `check_seeds`
///
/// Goal: the `seeds = [...], bump` constraint: accept `key` only if it is the canonical PDA for
/// `seeds`, and return the canonical bump so it can be stored.
///
/// Concept: a seed set usually has several valid bumps, so several valid addresses. If a program
/// accepts any of them, one user can create many "unique" accounts (this is the bug in the
/// capstone). Only the highest bump may be accepted.
///
/// Implement: the body of `check_seeds(seeds, key, program_id) -> Result<u8, AnchorError>`.
///
/// Rules: if `key` is the canonical PDA, return `Ok(bump)`. For any other key, including a valid
/// PDA with a lower bump, return `ConstraintSeeds`. If the address cannot be derived at all, that
/// is `ConstraintSeeds` too.
///
/// Run: `cargo test -p starter l2_3`
///
/// Done when: `l2_3_check_seeds_requires_canonical_bump` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. You already wrote the function that returns the canonical address and bump. Compare against
///    it.
/// 2. Whatever error derivation returns, the caller of this constraint should see
///    `ConstraintSeeds`.
pub fn check_seeds(seeds: &[&[u8]], key: &Pubkey, program_id: &Pubkey) -> Result<u8, AnchorError> {
    let (expected, bump) =
        find_program_address(seeds, program_id).map_err(|_| AnchorError::ConstraintSeeds)?;
    if expected != *key {
        return Err(AnchorError::ConstraintSeeds);
    }
    Ok(bump)
}

// ---------------------------------------------------------------- Level 3

pub const MAX_FEE_BPS: u16 = 1_000;
pub const CONFIG_SEED: &[u8] = b"config";

/// `#[account] #[derive(InitSpace)] pub struct Config { admin, fee_bps, bump }`
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u16,
    pub bump: u8,
}
impl AnchorAccount for Config {
    const NAME: &'static str = "Config";
}
pub const CONFIG_SPACE: usize = 8 + 32 + 2 + 1;

/// 3.1 `initialize_config`
///
/// Goal: write the `initialize` instruction that creates the program's `Config` account, with
/// every check Anchor's `init` + `seeds` + `Signer` would add.
///
/// Concept: the Accounts struct below is what you are re-implementing by hand. The most
/// important check is that an already-initialized config cannot be initialized again: otherwise
/// anyone could replace the admin.
///
/// Implement: the body of `initialize_config(program_id, config: &mut AccountInfo, admin:
/// &AccountInfo, fee_bps) -> Result<(), AnchorError>`.
///
/// Checks, in this order:
///   1. `admin.is_signer` is false: `ConstraintSigner`;
///   2. `config.key` is not the canonical PDA of `[CONFIG_SEED]` (use 2.3): `ConstraintSeeds`;
///   3. `config` is already in use, that is, not owned by the System Program, or already holds
///      data (non-empty data): `AccountAlreadyInUse`;
///   4. `fee_bps > MAX_FEE_BPS` (1000): `FeeTooHigh`.
///
/// On success: assign `config` to `program_id` and write a `Config { admin: admin.key, fee_bps,
/// bump }` into it, with the canonical bump found in step 2, padded to `CONFIG_SPACE` bytes
/// (`account_bytes` is given).
///
/// On any error: `config` must be exactly as it was.
///
/// Run: `cargo test -p starter l3_1`
///
/// Done when: `l3_1_initialize_config` and `l3_1_initialize_rejections_leave_state_unchanged`
/// pass. A fee of exactly `MAX_FEE_BPS` must be accepted.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Do all four checks before you modify anything.
/// 2. Step 3 has two ways to look "in use". The test re-initializes a live config, which is owned
///    by the program and has data.
///
/// The Accounts struct this re-implements by hand:
///
/// ```text
/// #[account(init, payer = admin, space = CONFIG_SPACE, seeds = [b"config"], bump)]
/// pub config: Account<'info, Config>,
/// #[account(mut)] pub admin: Signer<'info>,
/// ```
pub fn initialize_config(
    program_id: &Pubkey,
    config: &mut AccountInfo,
    admin: &AccountInfo,
    fee_bps: u16,
) -> Result<(), AnchorError> {
    if !admin.is_signer {
        return Err(AnchorError::ConstraintSigner);
    }
    let bump = check_seeds(&[CONFIG_SEED], &config.key, program_id)?;
    if config.owner != SYSTEM_PROGRAM_ID || !config.data.is_empty() {
        return Err(AnchorError::AccountAlreadyInUse);
    }
    if fee_bps > MAX_FEE_BPS {
        return Err(AnchorError::FeeTooHigh);
    }
    config.owner = *program_id;
    config.data = account_bytes(
        &Config {
            admin: admin.key,
            fee_bps,
            bump,
        },
        CONFIG_SPACE,
    );
    Ok(())
}

/// 3.2 `set_fee`
///
/// Goal: let the admin change the fee, and nobody else.
///
/// Concept: `has_one = admin` means the `admin` stored inside the config must be the account that
/// signed. Being *a* signer is not being *the* admin. The `bump = config.bump` part re-derives
/// the PDA with the stored bump to prove this is the real config account, not a look-alike.
///
/// Implement: the body of `set_fee(program_id, config: &mut AccountInfo, admin: &AccountInfo,
/// new_fee_bps) -> Result<(), AnchorError>`.
///
/// Checks, in this order:
///   1. load the config with your `load_account::<Config>` (exercise 2.1). Its errors pass
///      through (for example a config owned by another program is `AccountOwnedByWrongProgram`);
///   2. `admin.is_signer` is false: `ConstraintSigner`;
///   3. the stored `admin` is not `admin.key`: `ConstraintHasOne`;
///   4. `config.key` is not what the seeds `[CONFIG_SEED]` and the stored bump derive to:
///      `ConstraintSeeds`;
///   5. `new_fee_bps > MAX_FEE_BPS`: `FeeTooHigh`.
///
/// On success: write the config back with the new fee, same size (`CONFIG_SPACE`). On any error,
/// nothing changes.
///
/// Run: `cargo test -p starter l3_2` and `cargo test -p starter prop_fee`
///
/// Done when: `l3_2_set_fee_admin_only`, `l3_2_set_fee_rejects_lookalike_configs` and
/// `prop_fee_cap_holds` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Which function in 2.2 derives an address from a bump you already know?
/// 2. The look-alike test has a real, correctly-owned `Config` at the wrong address, and an
///    attacker-owned config naming the attacker as admin. Make sure each of them hits a different
///    check.
///
/// The Accounts struct this re-implements by hand:
///
/// ```text
/// #[account(mut, has_one = admin, seeds = [b"config"], bump = config.bump)]
/// pub config: Account<'info, Config>,
/// pub admin: Signer<'info>,
/// ```
pub fn set_fee(
    program_id: &Pubkey,
    config: &mut AccountInfo,
    admin: &AccountInfo,
    new_fee_bps: u16,
) -> Result<(), AnchorError> {
    let mut c: Config = load_account(program_id, config)?;
    if !admin.is_signer {
        return Err(AnchorError::ConstraintSigner);
    }
    if c.admin != admin.key {
        return Err(AnchorError::ConstraintHasOne);
    }
    if create_program_address(&[CONFIG_SEED], c.bump, program_id) != Ok(config.key) {
        return Err(AnchorError::ConstraintSeeds);
    }
    if new_fee_bps > MAX_FEE_BPS {
        return Err(AnchorError::FeeTooHigh);
    }
    c.fee_bps = new_fee_bps;
    config.data = account_bytes(&c, CONFIG_SPACE);
    Ok(())
}

/// Reward precision for `acc_reward_per_share` (MasterChef style).
pub const PRECISION: u128 = 1_000_000_000_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pool {
    pub total_staked: u64,
    /// Rewards per staked token, scaled by `PRECISION`.
    pub acc_reward_per_share: u128,
    /// Rewards that arrived while nothing was staked; paid to nobody.
    pub undistributed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserStake {
    pub owner: Pubkey,
    pub amount: u64,
    /// `amount * acc_reward_per_share / PRECISION` at the last update,
    /// rounded UP (against the user).
    pub reward_debt: u128,
}

/// 3.3 The staking pool: `distribute`, `pending`, `stake`, `unstake`
///
/// Goal: MasterChef-style reward accounting for a pool where rewards are shared pro rata among
/// stakers, without the pool ever paying out more than it received.
///
/// Concept: instead of updating every user on each reward, the pool keeps one running number,
/// `acc_reward_per_share` (rewards per staked token, scaled by `PRECISION`). A user's claim is
/// `amount * acc / PRECISION - reward_debt`, where `reward_debt` is that product at the user's
/// last update. Read the doc comment on `pending`: the rounding directions are the whole point.
/// `reward_debt_for` (rounds up) is given.
///
/// Implement: the bodies of four functions. No other code needs to change.
///   - `distribute(pool, rewards)`: raise `acc_reward_per_share` by `rewards * PRECISION /
///     total_staked`. If nobody is staked, add the rewards to `pool.undistributed` instead, and
///     change nothing else. Arithmetic overflow is `MathOverflow`.
///   - `pending(pool, user) -> Result<u64, _>`: `amount * acc_reward_per_share / PRECISION`
///     (rounded down) minus `reward_debt`, never below zero. If the result does not fit in `u64`,
///     `MathOverflow`.
///   - `stake(pool, user, signer, amount) -> Result<u64, _>`: pays out the user's pending rewards
///     (returns that number), then adds `amount` to `user.amount` and `pool.total_staked`, and
///     resets `user.reward_debt` to `reward_debt_for(<the user's new amount>,
///     pool.acc_reward_per_share)`.
///   - `unstake(pool, user, signer, amount) -> Result<(u64, u64), _>`: same signer rules; returns
///     `(rewards_paid, amount)`; reduces `user.amount` and `pool.total_staked` by `amount` and
///     resets `reward_debt` the same way (with the user's new amount).
///
/// Checks for `stake` and `unstake`, in this order: `signer.is_signer` is false:
/// `ConstraintSigner`. `signer.key != user.owner`: `ConstraintHasOne`. For `unstake` only,
/// `amount > user.amount`: `InsufficientStake`. Any overflow (for example `stake` of `u64::MAX`
/// on top of existing stake): `MathOverflow`.
///
/// On any error: `pool` and `user` must be exactly as before. Compute everything first and assign
/// last.
///
/// Run: `cargo test -p starter l3_3` and `cargo test -p starter prop_pool`
///
/// Done when: `l3_3_rewards_split_pro_rata`,
/// `l3_3_changing_a_stake_pays_what_was_pending`, `l3_3_staking_rejections`,
/// `l3_3_rewards_with_nobody_staked_are_parked` and `prop_pool_is_solvent` pass. The last one
/// runs random stake, unstake and distribute sequences by two users and asserts that total
/// rewards paid never exceed total rewards received, and that all staked tokens are returned.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Work the first test by hand: A stakes 100, B stakes 300, 400 rewards arrive. What should
///    `acc_reward_per_share` be, and why does a late joiner (the test's third staker) get 0?
/// 2. Why does the "nobody staked" case need its own branch? What would the division do?
/// 3. If only `prop_pool_is_solvent` fails, the logic is right and the rounding is wrong
///    somewhere. Re-read the doc comment on `pending`, and check which direction each function
///    rounds.
pub fn distribute(pool: &mut Pool, rewards: u64) -> Result<(), AnchorError> {
    if pool.total_staked == 0 {
        pool.undistributed = pool
            .undistributed
            .checked_add(rewards)
            .ok_or(AnchorError::MathOverflow)?;
        return Ok(());
    }
    let inc = (rewards as u128)
        .checked_mul(PRECISION)
        .ok_or(AnchorError::MathOverflow)?
        / pool.total_staked as u128;
    pool.acc_reward_per_share = pool
        .acc_reward_per_share
        .checked_add(inc)
        .ok_or(AnchorError::MathOverflow)?;
    Ok(())
}

/// 3.3 (cont.) Rewards `user` can claim right now: accrued rounded DOWN
/// minus `reward_debt` (which was rounded UP), floored at zero.
///
/// Why both roundings? The textbook MasterChef rounds both down, and the
/// property test `prop_pool_is_solvent` finds a sequence where the pool pays
/// out 1 unit more than it ever received. Rounding always goes against the
/// user (guide 00, section on rounding).
pub fn pending(pool: &Pool, user: &UserStake) -> Result<u64, AnchorError> {
    let accrued = (user.amount as u128)
        .checked_mul(pool.acc_reward_per_share)
        .ok_or(AnchorError::MathOverflow)?
        / PRECISION;
    let p = accrued.saturating_sub(user.reward_debt);
    u64::try_from(p).map_err(|_| AnchorError::MathOverflow)
}

/// Helper (given): `amount * acc / PRECISION`, rounded UP.
pub fn reward_debt_for(amount: u64, acc: u128) -> Result<u128, AnchorError> {
    let x = (amount as u128)
        .checked_mul(acc)
        .ok_or(AnchorError::MathOverflow)?;
    Ok(x.div_ceil(PRECISION))
}

/// 3.3 (cont.) `stake`: `signer` must sign and be `user.owner` (`has_one =
/// owner`). Pays out pending rewards first, then adds `amount`. Returns
/// the rewards paid. Nothing changes on error.
pub fn stake(
    pool: &mut Pool,
    user: &mut UserStake,
    signer: &AccountInfo,
    amount: u64,
) -> Result<u64, AnchorError> {
    if !signer.is_signer {
        return Err(AnchorError::ConstraintSigner);
    }
    if signer.key != user.owner {
        return Err(AnchorError::ConstraintHasOne);
    }
    let paid = pending(pool, user)?;
    let new_amount = user
        .amount
        .checked_add(amount)
        .ok_or(AnchorError::MathOverflow)?;
    let new_total = pool
        .total_staked
        .checked_add(amount)
        .ok_or(AnchorError::MathOverflow)?;
    let new_debt = reward_debt_for(new_amount, pool.acc_reward_per_share)?;
    user.amount = new_amount;
    user.reward_debt = new_debt;
    pool.total_staked = new_total;
    Ok(paid)
}

/// 3.3 (cont.) `unstake`: same signer rules; `InsufficientStake` if
/// `amount > user.amount`. Pays pending rewards, then removes `amount`.
/// Returns `(rewards_paid, amount)`.
pub fn unstake(
    pool: &mut Pool,
    user: &mut UserStake,
    signer: &AccountInfo,
    amount: u64,
) -> Result<(u64, u64), AnchorError> {
    if !signer.is_signer {
        return Err(AnchorError::ConstraintSigner);
    }
    if signer.key != user.owner {
        return Err(AnchorError::ConstraintHasOne);
    }
    if amount > user.amount {
        return Err(AnchorError::InsufficientStake);
    }
    let paid = pending(pool, user)?;
    let new_amount = user.amount - amount;
    let new_total = pool
        .total_staked
        .checked_sub(amount)
        .ok_or(AnchorError::MathOverflow)?;
    let new_debt = reward_debt_for(new_amount, pool.acc_reward_per_share)?;
    user.amount = new_amount;
    user.reward_debt = new_debt;
    pool.total_staked = new_total;
    Ok((paid, amount))
}
