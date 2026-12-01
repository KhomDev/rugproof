//! Blind target `gamma`: a counter program (native style, guide 01).
//!
//! The honest and exploit tests are the same suite every blind target ships:
//! this one is correct, so every exploit attempt is rejected. If you report
//! nothing here, you score full marks; if you invent a finding, the false
//! positive loses points.
//!
//! This file is what deploys. You are not told how many bugs it has.
//!
//! Local toy only: no real addresses, no network, nothing to deploy.

use model::*;

/// State of the counter program. Stored as `COUNTER_DISCRIMINATOR` + Borsh.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

pub const COUNTER_DISCRIMINATOR: [u8; 8] = *b"counter_";
pub const COUNTER_LEN: usize = 8 + 32 + 8;

pub fn decode(data: &[u8]) -> Result<u8, ProgramError> {
    match data {
        [0] => Ok(0),
        [1, rest @ ..] => {
            if rest.len() != 8 {
                return Err(ProgramError::InvalidInstructionData);
            }
            Ok(1)
        }
        [2] => Ok(2),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

pub fn increment(
    program_id: &Pubkey,
    counter_acc: &mut AccountInfo,
    authority: &AccountInfo,
    by: u64,
) -> Result<(), ProgramError> {
    if counter_acc.owner != *program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !counter_acc.is_writable {
        return Err(ProgramError::AccountNotWritable);
    }
    if !authority.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if counter_acc.data.len() != COUNTER_LEN || counter_acc.data[..8] != COUNTER_DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut c = Counter::try_from_slice(&counter_acc.data[8..])
        .map_err(|_| ProgramError::InvalidAccountData)?;
    if c.authority != authority.key {
        return Err(ProgramError::InvalidAuthority);
    }
    c.count = c
        .count
        .checked_add(by)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    let mut out = COUNTER_DISCRIMINATOR.to_vec();
    c.serialize(&mut out).expect("Vec writer cannot fail");
    counter_acc.data = out;
    Ok(())
}
