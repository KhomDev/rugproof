//! SBF target: the fixed lamport vault. The only difference from
//! `vault_flawed` is the `authority.is_signer` check before the transfer.
//!
//! State layout: `vault___` (8 bytes) || authority (32) || vault account (32).
#![allow(unexpected_cfgs)]

use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, program_error::ProgramError,
    pubkey::Pubkey,
};

entrypoint!(process_instruction);

pub const TAG: [u8; 8] = *b"vault___";
pub const LEN: usize = 8 + 32 + 32;

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let [state, vault, authority, destination, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if state.owner != program_id || vault.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !vault.is_writable || !destination.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }
    let amount = match data {
        [1, rest @ ..] => u64::from_le_bytes(
            rest.try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        ),
        _ => return Err(ProgramError::InvalidInstructionData),
    };

    let state_bytes = state.try_borrow_data()?;
    if state_bytes.len() != LEN || state_bytes[..8] != TAG {
        return Err(ProgramError::InvalidAccountData);
    }
    let stored =
        Pubkey::try_from(&state_bytes[8..40]).map_err(|_| ProgramError::InvalidAccountData)?;
    if stored != *authority.key {
        return Err(ProgramError::InvalidArgument);
    }
    // Without this, the authority of any other vault could empty this one.
    if state_bytes[40..72] != vault.key.to_bytes() {
        return Err(ProgramError::InvalidArgument);
    }
    if !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    let left = vault
        .lamports()
        .checked_sub(amount)
        .ok_or(ProgramError::InsufficientFunds)?;
    **vault.try_borrow_mut_lamports()? = left;
    **destination.try_borrow_mut_lamports()? = destination
        .lamports()
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    Ok(())
}
