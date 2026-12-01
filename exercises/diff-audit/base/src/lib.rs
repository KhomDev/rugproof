//! A clean, correct token vault: the "before" program for diff review.
//!
//! `deposit` and `withdraw` are fully checked: signer, mint and owner. The
//! changes under `../changes/` are PR-style diffs to THIS file. Some are safe
//! refactors; at least one removes a check. Read the diff, not the whole
//! program, and decide.
//!
//! Model only: plain Rust types, no network, nothing deployable.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pubkey(pub [u8; 32]);

impl Pubkey {
    pub const fn new_from_byte(b: u8) -> Self {
        Pubkey([b; 32])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenAccount {
    pub mint: Pubkey,
    pub owner: Pubkey,
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    pub mint: Pubkey,
    /// The token account that holds deposits (owned by the vault authority).
    pub token_account: Pubkey,
    pub shares: u64,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum VaultError {
    #[error("missing required signature")]
    MissingSigner,
    #[error("token account is for a different mint")]
    MintMismatch,
    #[error("token account has a different owner")]
    WrongAccount,
    #[error("insufficient funds")]
    InsufficientFunds,
    #[error("arithmetic overflow")]
    Overflow,
}

/// Deposit `amount` from the user's token account into the vault's.
///
/// Checks, in order: signer, the vault account is the vault's, the user
/// account is the signer's, then the checked move of funds.
pub fn deposit(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    if vault_token.mint != vault.mint || user_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = user_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    user_token.amount = left;
    vault.shares = vault
        .shares
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    Ok(())
}

/// Withdraw `amount` shares from the vault to the user's token account.
pub fn withdraw(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    if vault_token.mint != vault.mint || user_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = vault
        .shares
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    user_token.amount = user_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    vault.shares = left;
    Ok(())
}
