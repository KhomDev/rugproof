#![allow(unused_variables)]
//! Blind target `alpha`: a small refund desk (native style, guide 01).
//!
//! Read `process_instruction` like an auditor. For every account, ask: who
//! owns it, who signed, and which line proves each of those? Then write down
//! what you found in `findings.toml` and score it with the grader.
//!
//! This file is what deploys. There may be bugs, or there may be none. You
//! are not told how many.
//!
//! Local toy only: no real addresses, no network, nothing to deploy.

use model::*;

/// Stored in a program-owned account: who may refund from which bank.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct DeskState {
    pub operator: Pubkey,
    pub bank: Pubkey,
}

pub const DESK_TAG: [u8; 8] = *b"refund__";
pub const DESK_LEN: usize = 8 + 32 + 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeskInstruction {
    /// `[state (writable, ours, zeroed), operator (signer), bank (ours)]`
    Initialize,
    /// `[state, bank (writable), operator (signer), recipient (writable)]`
    Refund { amount: u64 },
}

pub fn decode(data: &[u8]) -> Result<DeskInstruction, ProgramError> {
    match data {
        [0] => Ok(DeskInstruction::Initialize),
        [1, rest @ ..] => Ok(DeskInstruction::Refund {
            amount: u64::from_le_bytes(
                rest.try_into()
                    .map_err(|_| ProgramError::InvalidInstructionData)?,
            ),
        }),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn load_state(acc: &AccountInfo) -> Result<DeskState, ProgramError> {
    if acc.data.len() != DESK_LEN || acc.data[..8] != DESK_TAG {
        return Err(ProgramError::InvalidAccountData);
    }
    DeskState::try_from_slice(&acc.data[8..]).map_err(|_| ProgramError::InvalidAccountData)
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    data: &[u8],
) -> Result<(), ProgramError> {
    match decode(data)? {
        DeskInstruction::Initialize => {
            let [state, operator, bank, ..] = accounts else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            if state.owner != *program_id || bank.owner != *program_id {
                return Err(ProgramError::IncorrectProgramId);
            }
            if !state.is_writable {
                return Err(ProgramError::AccountNotWritable);
            }
            if !operator.is_signer {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if state.data.len() != DESK_LEN {
                return Err(ProgramError::InvalidAccountData);
            }
            if state.data.iter().any(|&b| b != 0) {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            let mut out = DESK_TAG.to_vec();
            DeskState {
                operator: operator.key,
                bank: bank.key,
            }
            .serialize(&mut out)
            .expect("Vec writer cannot fail");
            state.data = out;
            Ok(())
        }
        DeskInstruction::Refund { amount } => {
            let [state, bank, operator, recipient, ..] = accounts else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            let s = load_state(state)?;
            if s.operator != operator.key {
                return Err(ProgramError::InvalidAuthority);
            }
            if !operator.is_signer {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if !bank.is_writable || !recipient.is_writable {
                return Err(ProgramError::AccountNotWritable);
            }
            if bank.key == recipient.key {
                return Err(ProgramError::InvalidAccountData);
            }
            let new_bank = bank
                .lamports
                .checked_sub(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            let new_recipient = recipient
                .lamports
                .checked_add(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            bank.lamports = new_bank;
            recipient.lamports = new_recipient;
            Ok(())
        }
    }
}
