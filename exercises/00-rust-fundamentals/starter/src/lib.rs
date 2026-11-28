#![allow(unused_variables)]
//! Starter code for guide 00 (Rust Fundamentals).
//! Replace every `todo!()` in this file.
//! The full test suite is in `tests/exercises.rs`.
//! Run `cargo test -p starter` from the workspace root, or `cargo test` from `starter/`.
//! Stuck? Reference answers are in `../solutions`.

use borsh::{BorshDeserialize, BorshSerialize};
use std::cell::RefCell;
use thiserror::Error;

/// A 32-byte address, like Solana's `Pubkey`.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, BorshSerialize, BorshDeserialize,
)]
pub struct Pubkey(pub [u8; 32]);

impl Pubkey {
    pub const fn new_from_byte(b: u8) -> Self {
        Pubkey([b; 32])
    }
}

/// A toy account: who controls it and how many lamports it holds.
#[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Account {
    pub owner: Pubkey,
    pub lamports: u64,
}

/// Errors for every exercise (exercise 1.3).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum VaultError {
    #[error("insufficient funds: have {have}, need {need}")]
    InsufficientFunds { have: u64, need: u64 },
    #[error("arithmetic overflow")]
    Overflow,
    #[error("invalid instruction data")]
    InvalidInstruction,
    #[error("account discriminator mismatch")]
    WrongAccountType,
    #[error("the same account was passed twice")]
    DuplicateAccount,
}

// ---------------------------------------------------------------- Level 1

/// 1.1 `longest`: lifetimes
///
/// Goal: return the longer of two string slices without copying either one.
///
/// Concept: a returned reference must say which input it borrows from (a lifetime parameter); the
/// signature already carries that.
///
/// Implement: the body of `longest(a, b)`.
///
/// Rules: longer by byte length (`str::len`). On a tie, return the first argument (`a`).
///
/// Run: `cargo test -p starter l1_1`
///
/// Done when: `l1_1_longest` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. The tie rule decides whether you compare with `>` or `>=`.
/// 2. There is nothing to allocate: return `a` or `b` as it is.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!("exercise: longest")
}

/// 1.2 `total_lamports`: overflow
///
/// Goal: add up the lamports of a list of accounts, and report failure instead of a wrong total
/// if the sum does not fit in `u64`.
///
/// Concept: `overflow-checks` can be switched off in release builds, and `wrapping_*` ignores it.
/// Money math has to say explicitly what happens on overflow.
///
/// Implement: the body of `total_lamports(accounts: &[Account]) -> Option<u64>`.
///
/// Rules: empty slice gives `Some(0)`. A sum that fits gives `Some(sum)`. Any overflow gives
/// `None` (for example `u64::MAX + 1`).
///
/// Run: `cargo test -p starter l1_2`
///
/// Done when: `l1_2_total_lamports` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Look at the integer methods whose names start with `checked_`: they return an `Option`.
/// 2. You want one `Option` for the whole list. Think about how a fold can stop at the first
///    `None`.
pub fn total_lamports(accounts: &[Account]) -> Option<u64> {
    todo!("exercise: total_lamports")
}

/// 1.3 `transfer`: borrowing and errors
///
/// Goal: move `amount` lamports from one account to another, and leave both accounts untouched if
/// anything fails.
///
/// Concept: validate first, write last. A half-applied transfer is how funds get created or
/// destroyed.
///
/// Implement: the body of `transfer(from, to, amount) -> Result<(), VaultError>`.
///
/// Rules:
///   - not enough lamports in `from`: `Err(VaultError::InsufficientFunds { have: <from's
///     balance>, need: <amount> })`;
///   - crediting `to` would overflow `u64`: `Err(VaultError::Overflow)`, and `from` must not have
///     been debited;
///   - success: `from` goes down and `to` goes up by exactly `amount`.
///   - The error type's message text is also tested (`l1_3_error_messages`): it comes from
///     `#[error(...)]` in the enum, which is already written.
///
/// Run: `cargo test -p starter l1_3` (plus `cargo test -p starter prop_transfer` for the property
/// test)
///
/// Done when: `l1_3_transfer_ok_and_errors`, `l1_3_error_messages` and `prop_transfer_conserves`
/// pass. The property test checks that the sum of both balances never changes, whatever the
/// amounts.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Compute both new balances into local variables before you assign to either account.
/// 2. Two different failure modes need two different `VaultError` variants. Check which error
///    each test expects.
pub fn transfer(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), VaultError> {
    todo!("exercise: transfer")
}

// ---------------------------------------------------------------- Level 2

/// Instructions for a tiny vault program.
#[derive(Debug, PartialEq, Eq)]
pub enum VaultInstruction {
    Initialize,
    Deposit { amount: u64 },
    Withdraw { amount: u64 },
}

/// 2.1 `decode_instruction`: enums and matching
///
/// Goal: turn raw instruction bytes into a `VaultInstruction`, rejecting anything malformed, and
/// never panic.
///
/// Concept: instruction data comes from an attacker. Decode it defensively.
///
/// Implement: the body of `decode_instruction(data: &[u8]) -> Result<VaultInstruction,
/// VaultError>`.
///
/// Input format: byte 0 is the tag. Tag `0` = `Initialize` (no payload). Tag `1` = `Deposit {
/// amount }`. Tag `2` = `Withdraw { amount }`. For tags 1 and 2 the payload is a little-endian
/// `u64`, exactly 8 bytes.
///
/// Rules: every malformed input returns `Err(VaultError::InvalidInstruction)`. That includes
/// empty data, an unknown tag (`3`, `255`), a missing or short payload, and extra trailing bytes
/// (`[0, 0]` is an error, and so is a 10-byte `Withdraw`).
///
/// Run: `cargo test -p starter l2_1` and `cargo test -p starter prop_decode`
///
/// Done when: `l2_1_decode_valid`, `l2_1_decode_adversarial` and `prop_decode_never_panics` pass
/// (the last one throws random bytes of length 0 to 63 at the function).
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Indexing with `data[0]` or `data[1..9]` panics on short input. Look for slice methods that
///    return an `Option` or a `Result` instead.
/// 2. Converting a slice into a `[u8; 8]` can fail, and that failure is exactly the "wrong
///    length" case.
pub fn decode_instruction(data: &[u8]) -> Result<VaultInstruction, VaultError> {
    todo!("exercise: decode_instruction")
}

/// 2.2 `top_holders`: iterators
///
/// Goal: return the owners of the `n` richest accounts, richest first.
///
/// Concept: iterator adapters (filter, sort, take, map) instead of manual loops, and stable
/// ordering.
///
/// Implement: the body of `top_holders(accounts, n) -> Vec<Pubkey>`.
///
/// Rules: accounts with `0` lamports are skipped. Ties keep input order (the test has two
/// accounts with 5 lamports: the earlier one comes first). `n = 0` gives an empty vector. `n`
/// larger than the number of eligible accounts returns all of them, with no panic.
///
/// Run: `cargo test -p starter l2_2`
///
/// Done when: `l2_2_top_holders` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Which of the standard library's sort functions keeps equal elements in their original
///    order?
/// 2. Sorting descending is easiest with a key wrapper rather than by reversing afterwards
///    (reversing would flip the order of ties).
pub fn top_holders(accounts: &[Account], n: usize) -> Vec<Pubkey> {
    todo!("exercise: top_holders")
}

/// 2.3 `borsh_len`: serialization
///
/// Goal: return the exact number of bytes an `Account` takes when serialized with Borsh.
///
/// Concept: Borsh is compact: fixed-size fields, no padding, no type tags. Predict the number
/// first (the test comment gives you the layout), then make the function confirm it.
///
/// Implement: the body of `borsh_len(account: &Account) -> usize`.
///
/// Rules: the test expects `40` for any `Account` (32-byte `Pubkey` plus an 8-byte `u64`).
///
/// Run: `cargo test -p starter l2_3`
///
/// Done when: `l2_3_borsh_len` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. `borsh` is already imported at the top of the file, and `Account` derives `BorshSerialize`.
/// 2. Serializing into a `Vec<u8>` and measuring it cannot fail for in-memory writers.
pub fn borsh_len(account: &Account) -> usize {
    todo!("exercise: borsh_len")
}

// ---------------------------------------------------------------- Level 3

/// Types stored in "accounts" carry an 8-byte tag so one type can't be
/// passed where another is expected (the "type cosplay" bug, guide 04).
pub trait Discriminator {
    const DISCRIMINATOR: [u8; 8];
}

#[derive(Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Vault {
    pub authority: Pubkey,
    pub balance: u64,
}
impl Discriminator for Vault {
    const DISCRIMINATOR: [u8; 8] = *b"vault___";
}

#[derive(Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Config {
    pub admin: Pubkey,
    pub fee_bps: u64,
}
impl Discriminator for Config {
    const DISCRIMINATOR: [u8; 8] = *b"config__";
}

/// 3.1 `store` and `load`: traits, generics, type cosplay
///
/// Goal: write a value as `DISCRIMINATOR` followed by its Borsh bytes, and read it back, refusing
/// data of the wrong type.
///
/// Concept: `Vault` and `Config` have the same shape (a `Pubkey` and a `u64`). Without an 8-byte
/// tag in front, an attacker could pass a `Config` account where a `Vault` is expected ("type
/// cosplay").
///
/// Implement: the bodies of two functions: `store<T>(value: &T) -> Vec<u8>` and `load<T>(data:
/// &[u8]) -> Result<T, VaultError>`.
///
/// Rules:
///   - `store` output starts with `T::DISCRIMINATOR` (8 bytes), then the Borsh bytes: 48 bytes
///     for a `Vault`.
///   - `load` of data that is too short (including empty) or has a different tag gives
///     `Err(VaultError::WrongAccountType)`.
///   - `load` of data with extra trailing bytes must also be an error (the test only checks
///     `is_err()`).
///   - Random bytes that do not start with `b"vault___"` must always give `WrongAccountType`
///     (`prop_load_rejects_random_bytes`).
///
/// Run: `cargo test -p starter l3_1` and `cargo test -p starter prop_load`
///
/// Done when: `l3_1_store_load_roundtrip`, `l3_1_type_cosplay_is_rejected` and
/// `prop_load_rejects_random_bytes` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. `T::DISCRIMINATOR` is an associated constant, available because `T: Discriminator`.
/// 2. Check the length before you slice, then check the tag, then deserialize. Which Borsh
///    deserialization function refuses leftover bytes?
pub fn store<T: Discriminator + BorshSerialize>(value: &T) -> Vec<u8> {
    todo!("exercise: store")
}

/// 3.1 (cont.) Load a `T`, rejecting data with the wrong discriminator
/// and data with trailing bytes.
pub fn load<T: Discriminator + BorshDeserialize>(data: &[u8]) -> Result<T, VaultError> {
    todo!("exercise: load")
}

/// 3.2 `deposit_shares` and `withdraw_assets`: share math
///
/// Goal: compute the shares minted for a deposit and the assets paid for burning shares, so that
/// the vault can never be drained by rounding.
///
/// Concept: rounding always goes against the user and in favour of the vault; use `u128` for
/// intermediate products so they cannot overflow.
///
/// Implement: the bodies of `deposit_shares(amount, total_assets, total_shares) -> Option<u64>`
/// and `withdraw_assets(shares, total_assets, total_shares) -> Option<u64>`.
///
/// Rules (from the tests):
///   - first deposit (no shares exist yet, `total_shares == 0`): 1:1, so `deposit_shares(100, 0,
///     0) == Some(100)`;
///   - otherwise `shares = amount * total_shares / total_assets`, rounded down
///     (`deposit_shares(10, 30, 10) == Some(3)`);
///   - `withdraw_assets(3, 31, 10) == Some(9)` (9.3 rounded down), and `withdraw_assets(11, 100,
///     10) == None` (you cannot burn more shares than exist);
///   - `deposit_shares(1, 0, 5) == None`: shares exist but the vault holds no assets, which is a
///     division by zero. Dividing by zero in `withdraw_assets` (no shares exist) is `None` as
///     well;
///   - a result above `u64::MAX` is `None` (`deposit_shares(u64::MAX, 1, u64::MAX)`).
///
/// Run: `cargo test -p starter l3_2` and `cargo test -p starter prop_no_free_money`
///
/// Done when: `l3_2_share_math_examples` and `prop_no_free_money` pass. The property test
/// deposits, then withdraws the shares it got, and asserts you never get back more than you put
/// in.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Integer division in Rust already rounds toward zero, which is "down" for unsigned numbers.
///    You only have to avoid overflow in the multiplication.
/// 2. Convert back with a conversion that reports failure instead of truncating.
pub fn deposit_shares(amount: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    todo!("exercise: deposit_shares")
}

/// 3.2 (cont.) Assets paid out for burning `shares`, rounded DOWN.
pub fn withdraw_assets(shares: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    todo!("exercise: withdraw_assets")
}

/// 3.3 `move_lamports`: `RefCell` and duplicate accounts
///
/// Goal: move `amount` between two `RefCell<u64>` cells, with an error (not a panic) when the two
/// arguments are the same cell or when a cell is already borrowed elsewhere.
///
/// Concept: Solana lets a caller pass the same account twice, and `RefCell` panics on a double
/// mutable borrow. Both have to be turned into ordinary errors.
///
/// Implement: the body of `move_lamports(from, to, amount) -> Result<(), VaultError>`.
///
/// Rules:
///   - `from` and `to` are the same cell: `Err(VaultError::DuplicateAccount)`, and nothing
///     changes;
///   - either cell is currently borrowed by someone else: return some `Err` (the test only checks
///     `is_err()`), and nothing changes;
///   - insufficient funds or overflow: return an error and leave both cells as they were;
///   - success: `from` is reduced and `to` is increased by `amount`.
///
/// Run: `cargo test -p starter l3_3`
///
/// Done when: `l3_3_move_lamports` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Two `&RefCell`s can be compared by address. Do that check before you borrow anything.
/// 2. `RefCell` has borrow methods that return a `Result` instead of panicking.
/// 3. As in 1.3, compute new values first and write them only when everything succeeded.
pub fn move_lamports(
    from: &RefCell<u64>,
    to: &RefCell<u64>,
    amount: u64,
) -> Result<(), VaultError> {
    todo!("exercise: move_lamports")
}
