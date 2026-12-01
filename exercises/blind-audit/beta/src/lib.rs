#![allow(dead_code)]
//! Blind target `beta`: a token staking pool (token/CPI style, guide 03).
//!
//! Users stake tokens into a pool through a Token-program CPI and withdraw
//! them later. Read `stake` and `unstake` like an auditor, write down what you
//! found in `findings.toml`, and score it with the grader.
//!
//! This file is what deploys. There may be bugs, or there may be none. You
//! are not told how many.
//!
//! Local toy only: no real addresses, no network, nothing to deploy.

use std::collections::BTreeMap;

use model::*;

/// A program that can be the target of a token-transfer CPI.
pub trait TokenProgram {
    fn transfer(
        &self,
        from: &mut TokenAccount,
        to: &mut TokenAccount,
        authority: &Pubkey,
        amount: u64,
    ) -> Result<(), SecurityError>;
}

/// The real Token program's transfer rules (owner-signed, same mint, funds).
pub struct SplToken;
impl TokenProgram for SplToken {
    fn transfer(
        &self,
        from: &mut TokenAccount,
        to: &mut TokenAccount,
        authority: &Pubkey,
        amount: u64,
    ) -> Result<(), SecurityError> {
        if from.mint != to.mint {
            return Err(SecurityError::MintMismatch);
        }
        if from.owner != *authority {
            return Err(SecurityError::OwnerOrDelegateRequired);
        }
        let f = from
            .amount
            .checked_sub(amount)
            .ok_or(SecurityError::InsufficientFunds)?;
        let t = to
            .amount
            .checked_add(amount)
            .ok_or(SecurityError::Overflow)?;
        from.amount = f;
        to.amount = t;
        Ok(())
    }
}

/// The deployed programs a CPI can reach, by program id.
#[derive(Default)]
pub struct Programs {
    map: BTreeMap<Pubkey, Box<dyn TokenProgram>>,
}

impl Programs {
    pub fn with_spl_token() -> Self {
        let mut p = Programs::default();
        p.deploy(TOKEN_PROGRAM_ID, Box::new(SplToken));
        p
    }
    pub fn deploy(&mut self, id: Pubkey, program: Box<dyn TokenProgram>) {
        self.map.insert(id, program);
    }
    pub fn invoke_transfer(
        &self,
        id: &Pubkey,
        from: &mut TokenAccount,
        to: &mut TokenAccount,
        authority: &Pubkey,
        amount: u64,
    ) -> Result<(), SecurityError> {
        self.map
            .get(id)
            .ok_or(SecurityError::ArbitraryCpi)?
            .transfer(from, to, authority, amount)
    }
}

/// A token account as passed to the instruction: its address plus its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenAccountInfo {
    pub key: Pubkey,
    pub state: TokenAccount,
}

/// The PDA that owns every pool's token account (signs withdrawals).
pub const POOL_AUTHORITY: Pubkey = Pubkey::new_from_byte(0xA1);

/// A staking pool. Loaded and owner-checked already: trusted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Staking {
    pub mint: Pubkey,
    pub pool_token: Pubkey,
    pub total_staked: u64,
    pub stakes: BTreeMap<Pubkey, u64>,
}

/// `stake(amount)`: move `amount` tokens from the user's token account into
/// the pool's token account via a Token-program CPI, then credit `amount`
/// staked tokens.
pub fn stake(
    programs: &Programs,
    staking: &mut Staking,
    user: &AccountInfo,
    user_token: &mut TokenAccountInfo,
    pool_token: &mut TokenAccountInfo,
    token_program: &Pubkey,
    amount: u64,
) -> Result<(), SecurityError> {
    if !user.is_signer {
        return Err(SecurityError::MissingRequiredSignature);
    }
    if pool_token.state.mint != staking.mint {
        return Err(SecurityError::MintMismatch);
    }
    let new_total = staking
        .total_staked
        .checked_add(amount)
        .ok_or(SecurityError::Overflow)?;
    programs.invoke_transfer(
        token_program,
        &mut user_token.state,
        &mut pool_token.state,
        &user.key,
        amount,
    )?;
    *staking.stakes.entry(user.key).or_default() += amount;
    staking.total_staked = new_total;
    Ok(())
}

/// `unstake(amount)`: burn `amount` staked tokens and send `amount` tokens
/// from the pool's token account (POOL_AUTHORITY signs as PDA) to the user's.
pub fn unstake(
    programs: &Programs,
    staking: &mut Staking,
    user: &AccountInfo,
    pool_token: &mut TokenAccountInfo,
    user_token: &mut TokenAccountInfo,
    token_program: &Pubkey,
    amount: u64,
) -> Result<(), SecurityError> {
    if !user.is_signer {
        return Err(SecurityError::MissingRequiredSignature);
    }
    if *token_program != TOKEN_PROGRAM_ID {
        return Err(SecurityError::ArbitraryCpi);
    }
    if pool_token.state.mint != staking.mint {
        return Err(SecurityError::MintMismatch);
    }
    let have = staking.stakes.get(&user.key).copied().unwrap_or(0);
    let left = have
        .checked_sub(amount)
        .ok_or(SecurityError::InsufficientFunds)?;
    programs.invoke_transfer(
        token_program,
        &mut pool_token.state,
        &mut user_token.state,
        &POOL_AUTHORITY,
        amount,
    )?;
    staking.stakes.insert(user.key, left);
    staking.total_staked -= amount;
    Ok(())
}
