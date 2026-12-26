//! Reference solutions for guide 01 (Solana Foundations).
//! The account model lives in `src/model.rs`; every exercise here is a
//! check a real Solana program (or the runtime itself) has to perform.

mod model;
pub use model::*;

// ---------------------------------------------------------------- Level 1

/// Rent constants from the Solana runtime (`solana_program::rent`).
pub const ACCOUNT_STORAGE_OVERHEAD: u64 = 128;
pub const LAMPORTS_PER_BYTE_YEAR: u64 = 3_480;
pub const EXEMPTION_THRESHOLD_YEARS: u64 = 2;

/// 1.1 `rent_exempt_minimum`
///
/// Goal: compute the lamports an account with `data_len` bytes of data must hold to be rent
/// exempt.
///
/// Concept: every account must hold at least this balance. A transaction that would leave an
/// account with less (but not zero) fails with `InsufficientFundsForRent`. The constants
/// (`ACCOUNT_STORAGE_OVERHEAD`, `LAMPORTS_PER_BYTE_YEAR`, `EXEMPTION_THRESHOLD_YEARS`) are
/// already defined above the function. They are mainnet's original values: mainnet lowered the
/// price per byte in 2026, so a real program reads it with `Rent::get()` instead.
///
/// Implement: the body of `rent_exempt_minimum(data_len: usize) -> Option<u64>`.
///
/// Rules: `(128 + data_len) * 3480 * 2`, and `None` if any step overflows (the test passes
/// `usize::MAX`). With the original price, 0 bytes gives `890_880`, a token account (165 bytes)
/// gives `2_039_280`, a mint (82 bytes) gives `1_461_600`.
///
/// Run: `cargo test -p starter l1_1` and `cargo test -p starter prop_rent`
///
/// Done when: `l1_1_rent_matches_mainnet_values` and `prop_rent_is_monotonic` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. The types differ (`usize` in, `u64` out). Decide where you convert, and make sure the
///    conversion cannot silently truncate.
/// 2. Every multiplication and addition is a place to overflow. Use the checked operations.
pub fn rent_exempt_minimum(data_len: usize) -> Option<u64> {
    let len = u64::try_from(data_len).ok()?;
    ACCOUNT_STORAGE_OVERHEAD
        .checked_add(len)?
        .checked_mul(LAMPORTS_PER_BYTE_YEAR)?
        .checked_mul(EXEMPTION_THRESHOLD_YEARS)
}

/// 1.2 `can_modify`
///
/// Goal: answer "may this program debit lamports from, or write data to, this account?".
///
/// Concept: the runtime only lets an account's owner program change its data or take lamports
/// from it; the account must also be writable, and executable accounts are never modifiable.
///
/// Implement: the body of `can_modify(program_id, account) -> bool`.
///
/// Rules: `true` only when `account.owner == program_id`, `account.is_writable` is true and
/// `account.executable` is false. Each of the three conditions has its own test case.
///
/// Run: `cargo test -p starter l1_2`
///
/// Done when: `l1_2_can_modify_matrix` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. It is one boolean expression with three terms.
/// 2. Compare *owner* with `program_id`, not the account's own `key`.
pub fn can_modify(program_id: &Pubkey, account: &AccountInfo) -> bool {
    account.owner == *program_id && account.is_writable && !account.executable
}

/// 1.3 `require_signer`
///
/// Goal: fail unless the account signed the transaction.
///
/// Concept: the most common missing check in Solana programs. Knowing someone's public key proves
/// nothing; only `is_signer` proves they approved.
///
/// Implement: the body of `require_signer(account) -> Result<(), ProgramError>`.
///
/// Rules: signer gives `Ok(())`. Otherwise `MissingRequiredSignature`.
///
/// Run: `cargo test -p starter l1_3`
///
/// Done when: `l1_3_require_signer` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// Nothing else about the account matters here: not its owner, not its lamports.
pub fn require_signer(account: &AccountInfo) -> Result<(), ProgramError> {
    if account.is_signer {
        Ok(())
    } else {
        Err(ProgramError::MissingRequiredSignature)
    }
}

// ---------------------------------------------------------------- Level 2

/// 2.1 `next_account`
///
/// Goal: take the next account from an iterator, and report an error when there is none.
///
/// Concept: this is what `solana_program::account_info::next_account_info` does. Programs index
/// into the account list with attacker-chosen lengths, and an out-of-bounds index would panic.
///
/// Implement: the body of `next_account<'a, I>(iter: &mut I) -> Result<&'a AccountInfo,
/// ProgramError>`.
///
/// Rules: the accounts come back in order. When the iterator is exhausted, return
/// `NotEnoughAccountKeys`.
///
/// Run: `cargo test -p starter l2_1`
///
/// Done when: `l2_1_next_account` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// `Iterator::next` already returns an `Option`. Turn the `None` case into the error.
pub fn next_account<'a, I>(iter: &mut I) -> Result<&'a AccountInfo, ProgramError>
where
    I: Iterator<Item = &'a AccountInfo>,
{
    iter.next().ok_or(ProgramError::NotEnoughAccountKeys)
}

/// Instructions of the counter program built in Level 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterInstruction {
    Initialize,
    Increment { by: u64 },
    Close,
}

/// 2.2 `decode_counter_ix`
///
/// Goal: parse instruction bytes into a `CounterInstruction`, and never panic.
///
/// Implement: the body of `decode_counter_ix(data) -> Result<CounterInstruction, ProgramError>`.
///
/// Input format: byte 0 is the tag. `0` = `Initialize` (no payload). `1` = `Increment { by }`,
/// followed by exactly 8 bytes (little-endian `u64`). `2` = `Close` (no payload).
///
/// Rules: every other input is `InvalidInstructionData`: empty data, an unknown tag, a payload of
/// the wrong length (too short or too long), and a payload on a tag that takes none (`[0, 0]`,
/// `[2, 0]`).
///
/// Run: `cargo test -p starter l2_2` and `cargo test -p starter prop_decode`
///
/// Done when: `l2_2_decode_valid`, `l2_2_decode_adversarial` and `prop_decode_never_panics` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. If you match on the slice's shape rather than indexing into it, "wrong length" falls out of
///    the pattern.
/// 2. Converting a slice to `[u8; 8]` fails when the length is not 8.
pub fn decode_counter_ix(data: &[u8]) -> Result<CounterInstruction, ProgramError> {
    match data {
        [0] => Ok(CounterInstruction::Initialize),
        [1, rest @ ..] => {
            let bytes: [u8; 8] = rest
                .try_into()
                .map_err(|_| ProgramError::InvalidInstructionData)?;
            Ok(CounterInstruction::Increment {
                by: u64::from_le_bytes(bytes),
            })
        }
        [2] => Ok(CounterInstruction::Close),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

/// 2.3 `check_transition`: the runtime's account rules
///
/// Goal: play the Solana runtime. Given every account *before* and *after* a program ran, reject
/// the transaction if any rule was broken.
///
/// Concept: these are the invariants the real runtime enforces after each instruction. Knowing
/// them tells you what a malicious program cannot do, so you know which checks your own program
/// does not have to write.
///
/// Implement: the body of `check_transition(program_id, before, after) -> Result<(),
/// ProgramError>`.
/// - Rules (this is how the tests exercise them):
///   1. `before` and `after` must be the same accounts in the same order (compare the keys and
///      the lengths), otherwise `InvalidAccountData`.
///   2. Total lamports unchanged (minting or burning is a violation).
///   3. An executable account must not change at all.
///   4. A read-only account (`is_writable == false`) must not change at all, even if the program
///      owns it.
///   5. For an account not owned by `program_id`: data unchanged, owner unchanged, lamports may
///      only go up.
///   6. If an account's owner changes, its new data must be all zeroes.
///   - A violation of rules 2 to 6 is `Err(ProgramError::RuntimeViolation("..."))`. The text is
///     yours; the tests only match the variant.
///   - A legal "close" must be accepted: the owner zeroes the data, moves its lamports to a
///     writable account, and hands the account back to the System Program.
///
/// Run: `cargo test -p starter l2_3`
///
/// Done when: `l2_3_honest_transfer_is_allowed`, `l2_3_runtime_rules_reject_each_violation` and
/// `l2_3_owner_can_close_by_zeroing_and_reassigning` pass. Later,
/// `prop_program_obeys_runtime_rules` calls your `check_transition` after every instruction, so a
/// bug here can show up as a failure in exercise 3.2.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Go through the rules one by one and write one `if` per rule. Each test case in
///    `l2_3_runtime_rules_reject_each_violation` breaks exactly one rule, so you can read them in
///    order.
/// 2. Add up lamports in a type wide enough that the check itself cannot overflow.
/// 3. Compare "before" fields with "after" fields. "Not owned by `program_id`" is judged on the
///    before state.
pub fn check_transition(
    program_id: &Pubkey,
    before: &[AccountInfo],
    after: &[AccountInfo],
) -> Result<(), ProgramError> {
    use ProgramError::RuntimeViolation as V;
    if before.len() != after.len() || before.iter().zip(after).any(|(b, a)| b.key != a.key) {
        return Err(ProgramError::InvalidAccountData);
    }
    let sum = |v: &[AccountInfo]| v.iter().map(|a| a.lamports as u128).sum::<u128>();
    if sum(before) != sum(after) {
        return Err(V("lamports not conserved"));
    }
    for (b, a) in before.iter().zip(after) {
        let unchanged = b.lamports == a.lamports
            && b.data == a.data
            && b.owner == a.owner
            && b.executable == a.executable;
        if b.executable && !unchanged {
            return Err(V("executable account modified"));
        }
        if !b.is_writable && !unchanged {
            return Err(V("read-only account modified"));
        }
        if b.owner != *program_id {
            if a.data != b.data {
                return Err(V("data of foreign account modified"));
            }
            if a.lamports < b.lamports {
                return Err(V("foreign account debited"));
            }
            if a.owner != b.owner {
                return Err(V("owner changed by non-owner"));
            }
        }
        if a.owner != b.owner && a.data.iter().any(|&x| x != 0) {
            return Err(V("owner change requires zeroed data"));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- Level 3

/// State of the counter program. Stored as `COUNTER_DISCRIMINATOR` + Borsh.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

pub const COUNTER_DISCRIMINATOR: [u8; 8] = *b"counter_";
pub const COUNTER_LEN: usize = 8 + 32 + 8;

/// 3.1 `load_counter`
///
/// Goal: read a `Counter` from an account, trusting it only after three checks.
///
/// Concept: an attacker can create an account with byte-identical data under their own program.
/// Without an owner check you would trust a fake. The length and discriminator checks stop type
/// confusion and short buffers.
///
/// Implement: the body of `load_counter(program_id, account) -> Result<Counter, ProgramError>`.
/// (`store_counter` below it is given.)
///
/// Rules, in this order:
///   1. owner is not `program_id`: `IncorrectProgramId`;
///   2. data length is not exactly `COUNTER_LEN` (48): `InvalidAccountData`;
///   3. the first 8 bytes are not `COUNTER_DISCRIMINATOR`: `InvalidAccountData`;
///   4. otherwise deserialize the remaining bytes with Borsh.
///
/// Run: `cargo test -p starter l3_1`
///
/// Done when: `l3_1_load_counter_checks_owner_length_and_tag` passes.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Check the length before you slice, or the slice itself panics.
/// 2. A deserialization failure is an `InvalidAccountData` too.
pub fn load_counter(program_id: &Pubkey, account: &AccountInfo) -> Result<Counter, ProgramError> {
    if account.owner != *program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    if account.data.len() != COUNTER_LEN || account.data[..8] != COUNTER_DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }
    Counter::try_from_slice(&account.data[8..]).map_err(|_| ProgramError::InvalidAccountData)
}

/// Helper (given): write `COUNTER_DISCRIMINATOR` + Borsh bytes into the account.
pub fn store_counter(account: &mut AccountInfo, counter: &Counter) {
    let mut out = COUNTER_DISCRIMINATOR.to_vec();
    counter.serialize(&mut out).expect("Vec writer cannot fail");
    account.data = out;
}

/// 3.2 `process_instruction`: the counter program
///
/// Goal: implement the full program: `Initialize`, `Increment { by }` and `Close`, with every
/// check in place, so that a failed instruction changes nothing.
///
/// Concept: validate everything, then write. Reuse your earlier functions: `decode_counter_ix`
/// (2.2), `require_signer` (1.3), `rent_exempt_minimum` (1.1), `load_counter` (3.1).
///
/// Implement: the body of `process_instruction(program_id, accounts: &mut [AccountInfo], data) ->
/// Result<(), ProgramError>`.
///
/// Accounts per instruction:
///   - `Initialize`: `[counter, authority]`. `Increment`: `[counter, authority]`. `Close`:
///     `[counter, authority, destination]`.
///   - Account 0 is always the counter. Account 1 is always the authority. For `Close`, account 2
///     receives the lamports.
/// - Expected errors (each is a test case; the combination is how the tests tell the attacks
///   apart):
///
/// | Situation | Returns |
///
/// | --- | --- |
///
/// | bad instruction data | `InvalidInstructionData` |
///
/// | too few accounts for this instruction | `NotEnoughAccountKeys` |
///
/// | counter not owned by `program_id` | `IncorrectProgramId` |
///
/// | counter not writable | `AccountNotWritable` |
///
/// | authority did not sign | `MissingRequiredSignature` |
///
/// | `Initialize`: data length is not `COUNTER_LEN` | `InvalidAccountData` |
///
/// | `Initialize`: data is not all zeroes (already initialized) | `AccountAlreadyInitialized` |
///
/// | `Initialize`: lamports below the rent-exempt minimum | `AccountNotRentExempt` |
///
/// | `Increment`/`Close`: signer is not the stored authority | `InvalidAuthority` |
///
/// | `Increment`: counter would pass `u64::MAX` | `ArithmeticOverflow` |
///
/// | `Close`: destination is the counter itself | `InvalidAccountData` |
///
/// | `Close`: destination not writable | `AccountNotWritable` |
///
/// What each instruction does on success:
///   - `Initialize`: stores `Counter { authority, count: 0 }` using the given `store_counter`.
///   - `Increment`: `count += by`.
///   - `Close`: all of the counter's lamports go to the destination, the data is zeroed, and the
///     owner is set back to `SYSTEM_PROGRAM_ID`. After that, someone refunding lamports to the
///     closed address does not bring it back to life: the owner check in `load_counter` rejects
///     it.
///
/// Run: `cargo test -p starter l3_2` and `cargo test -p starter prop_`
///
/// Done when: all six `l3_2_*` tests pass, plus `prop_program_obeys_runtime_rules` and
/// `prop_counter_only_grows_and_only_for_alice`. The first of these throws random accounts and
/// bytes at your program, and requires that it never panics, that `check_transition` accepts
/// everything it did, and that every failed call leaves the accounts byte-for-byte unchanged.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Work in phases: decode, count accounts, check the counter's owner and writability, check
///    the signer, then do the instruction-specific checks. Mutate accounts only in the last step.
/// 2. `accounts[0]` and `accounts[1]` cannot be borrowed mutably and immutably at once. Split the
///    slice, or finish reading one before writing the other.
/// 3. If the property test fails with a short random input, look at what your code does with an
///    empty account list or a one-account list.
/// 4. Debug with a single unit test first (`l3_2_initialize_and_increment`), then the rejections,
///    then the properties.
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &mut [AccountInfo],
    data: &[u8],
) -> Result<(), ProgramError> {
    let ix = decode_counter_ix(data)?;
    let needed = if ix == CounterInstruction::Close {
        3
    } else {
        2
    };
    if accounts.len() < needed {
        return Err(ProgramError::NotEnoughAccountKeys);
    }
    let (counter_acc, rest) = accounts.split_first_mut().expect("len checked");
    if counter_acc.owner != *program_id {
        return Err(ProgramError::IncorrectProgramId);
    }
    if !counter_acc.is_writable {
        return Err(ProgramError::AccountNotWritable);
    }
    require_signer(&rest[0])?;
    let authority = rest[0].key;

    match ix {
        CounterInstruction::Initialize => {
            if counter_acc.data.len() != COUNTER_LEN {
                return Err(ProgramError::InvalidAccountData);
            }
            if counter_acc.data.iter().any(|&b| b != 0) {
                return Err(ProgramError::AccountAlreadyInitialized);
            }
            let min = rent_exempt_minimum(COUNTER_LEN).ok_or(ProgramError::ArithmeticOverflow)?;
            if counter_acc.lamports < min {
                return Err(ProgramError::AccountNotRentExempt);
            }
            store_counter(
                counter_acc,
                &Counter {
                    authority,
                    count: 0,
                },
            );
        }
        CounterInstruction::Increment { by } => {
            let mut c = load_counter(program_id, counter_acc)?;
            if c.authority != authority {
                return Err(ProgramError::InvalidAuthority);
            }
            c.count = c
                .count
                .checked_add(by)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            store_counter(counter_acc, &c);
        }
        CounterInstruction::Close => {
            let c = load_counter(program_id, counter_acc)?;
            if c.authority != authority {
                return Err(ProgramError::InvalidAuthority);
            }
            let dest = &mut rest[1];
            if dest.key == counter_acc.key {
                return Err(ProgramError::InvalidAccountData);
            }
            if !dest.is_writable {
                return Err(ProgramError::AccountNotWritable);
            }
            dest.lamports = dest
                .lamports
                .checked_add(counter_acc.lamports)
                .ok_or(ProgramError::ArithmeticOverflow)?;
            counter_acc.lamports = 0;
            counter_acc.data.iter_mut().for_each(|b| *b = 0);
            counter_acc.owner = SYSTEM_PROGRAM_ID;
        }
    }
    Ok(())
}
