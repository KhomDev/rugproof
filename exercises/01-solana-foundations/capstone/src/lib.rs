#![allow(unused_variables)]
//! CAPSTONE 01: audit the treasury program (guide 01: signers and owners).
//!
//! It compiles, the honest tests pass, and it can be drained.
//! `cargo test -p capstone` runs `exploit_*` tests that play the attacker
//! locally; each one fails with "EXPLOIT SUCCEEDED" until you fix the bug.
//!
//! TODO(you):
//! 1. Read `process_instruction` like an auditor. For every account, ask:
//!    who owns it, who signed, and which check proves each of those?
//! 2. Write down the missing sentence for each bug (there are two).
//! 3. Patch this file until `cargo test -p capstone` is all green.
//! 4. Compare with `../capstone-solution` (no peeking before step 2).
//!
//! TASK CARD
//! Goal: the code compiles and the `honest_*` tests pass, but it contains two planted bugs. Find
//!   both, explain each in one sentence, and fix them.
//! Edit: only this file. Never edit `tests/capstone.rs`, and keep `../capstone-solution` closed
//!   until you have written your two sentences (step 2).
//! Where to look: The function to read is `process_instruction`. For every account it uses, write
//!   down who owns it, who signed it, and the line that proves each.
//! What the tests do (`tests/capstone.rs`):
//!   - `honest_*`: normal use. They pass now and must still pass after your fix, so you cannot
//!     fix a bug by rejecting everything.
//!   - `exploit_unsigned_authority_cannot_withdraw`: one attacker names someone else as
//!     authority.
//!   - `exploit_fake_state_from_attacker_program_is_rejected`: another attacker brings state she
//!     created herself.
//!   - `exploit_prop_mallory_never_profits`: random combinations of real or fake state, whose key
//!     is named, and signed or unsigned: Mallory must never take a single lamport.
//! Run:
//!   - `cargo test -p capstone`: the first run shows the honest tests passing and the exploit
//!     tests failing with `EXPLOIT SUCCEEDED: ...`. That message is the attack working.
//!   - `cargo test -p capstone exploit_`: only the attacker's moves.
//!   - `cargo test -p capstone -- --nocapture`: also print what the attack did.
//! Your two sentences: write each bug as "Because the program never checks ___, an attacker can
//!   ___." If you can fill in both blanks you understand the bug. If you can only say "the test
//!   fails", keep reading the code.
//! Done when:
//!   1. `cargo test -p capstone` is entirely green: every `honest_*` and every `exploit_*` test
//!      passes, and `tests/capstone.rs` is unchanged;
//!   2. your two sentences match the two `// FIX` blocks in `../capstone-solution/src/lib.rs`
//!      (each block replaces the `// WAS:` line under it).
//! Do not special-case the numbers or accounts the tests use: the `exploit_prop_*` test sends
//!   random sequences, so only a real fix passes it.
//!
//! Local toy only: no real addresses, no network, nothing to deploy.

mod model;
pub use model::*;

/// Stored in a program-owned account: who may withdraw from which treasury.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct VaultState {
    pub authority: Pubkey,
    pub treasury: Pubkey,
}

pub const STATE_TAG: [u8; 8] = *b"vstate__";
pub const STATE_LEN: usize = 8 + 32 + 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreasuryInstruction {
    /// `[state (writable, ours, zeroed), treasury (ours), authority (signer)]`
    Initialize,
    /// `[state, treasury (writable), authority (signer), destination (writable)]`
    Withdraw { amount: u64 },
}

pub fn decode(data: &[u8]) -> Result<TreasuryInstruction, ProgramError> {
    match data {
        [0] => Ok(TreasuryInstruction::Initialize),
        [1, rest @ ..] => Ok(TreasuryInstruction::Withdraw {
            amount: u64::from_le_bytes(
                rest.try_into()
                    .map_err(|_| ProgramError::InvalidInstructionData)?,
            ),
        }),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn load_state(program_id: &Pubkey, acc: &AccountInfo) -> Result<VaultState, ProgramError> {
    if acc.data.len() != STATE_LEN || acc.data[..8] != STATE_TAG {
        return Err(ProgramError::InvalidAccountData);
    }
    VaultState::try_from_slice(&acc.data[8..]).map_err(|_| ProgramError::InvalidAccountData)
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    data: &[u8],
) -> Result<(), ProgramError> {
    match decode(data)? {
        TreasuryInstruction::Initialize => {
            let [state, treasury, authority, ..] = accounts else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            if state.owner != *program_id || treasury.owner != *program_id {
                return Err(ProgramError::IncorrectProgramId);
            }
            if !state.is_writable {
                return Err(ProgramError::AccountNotWritable);
            }
            if !authority.is_signer {
                return Err(ProgramError::MissingRequiredSignature);
            }
            if state.data.len() != STATE_LEN {
                return Err(ProgramError::InvalidAccountData);
            }
            if state.data.iter().any(|&b| b != 0) {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            let mut out = STATE_TAG.to_vec();
            VaultState {
                authority: authority.key,
                treasury: treasury.key,
            }
            .serialize(&mut out)
            .expect("Vec writer cannot fail");
            state.data = out;
            Ok(())
        }
        TreasuryInstruction::Withdraw { amount } => {
            let [state, treasury, authority, destination, ..] = accounts else {
                return Err(ProgramError::NotEnoughAccountKeys);
            };
            let s = load_state(program_id, state)?;
            if s.treasury != treasury.key {
                return Err(ProgramError::InvalidAccountData);
            }
            if s.authority != authority.key {
                return Err(ProgramError::InvalidAuthority);
            }
            if !treasury.is_writable || !destination.is_writable {
                return Err(ProgramError::AccountNotWritable);
            }
            if treasury.key == destination.key {
                return Err(ProgramError::InvalidAccountData);
            }
            let new_treasury = treasury
                .lamports
                .checked_sub(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            let new_dest = destination
                .lamports
                .checked_add(amount)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            treasury.lamports = new_treasury;
            destination.lamports = new_dest;
            Ok(())
        }
    }
}
