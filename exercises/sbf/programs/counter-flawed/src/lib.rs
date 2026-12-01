//! SBF target: a counter whose authority is never required to sign.
//!
//! `Increment` compares the caller's key with the stored authority but never
//! checks `is_signer`, so anyone can name the authority in the account list
//! and move the counter. The fixed twin adds that one check.
//!
//! State layout: `counter_` (8 bytes) || authority (32) || count (u64 LE).
#![allow(unexpected_cfgs)]

use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, program_error::ProgramError,
    pubkey::Pubkey,
};

entrypoint!(process_instruction);

pub const TAG: [u8; 8] = *b"counter_";
pub const LEN: usize = 8 + 32 + 8;

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: &[u8],
) -> ProgramResult {
    let [state, authority, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    if state.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !state.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }
    let amount = match data {
        [1, rest @ ..] => u64::from_le_bytes(
            rest.try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?,
        ),
        _ => return Err(ProgramError::InvalidInstructionData),
    };

    let mut bytes = state.try_borrow_mut_data()?;
    if bytes.len() != LEN || bytes[..8] != TAG {
        return Err(ProgramError::InvalidAccountData);
    }
    let stored = Pubkey::try_from(&bytes[8..40]).map_err(|_| ProgramError::InvalidAccountData)?;
    if stored != *authority.key {
        return Err(ProgramError::InvalidArgument);
    }
    // FLAWED: the authority's signature is never checked.
    let count = u64::from_le_bytes(
        bytes[40..48]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?,
    );
    let next = count
        .checked_add(amount)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    bytes[40..48].copy_from_slice(&next.to_le_bytes());
    Ok(())
}
