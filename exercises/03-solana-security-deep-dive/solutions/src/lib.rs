//! Reference solutions for guide 03 (Solana Security Deep-Dive).
//! Runtime and SPL Token invariants written out as code: every function is
//! one sentence from the guide's checklists that a program must make true.

mod model;
pub use model::*;

// ---------------------------------------------------------------- Level 1

/// 1.1 `check_owner`
///
/// Goal: accept an account only if it is owned by the program you expect.
///
/// Concept: data in an account is only as trustworthy as the program that owns it. An attacker
/// can create an account with any bytes, but only under a program they control.
///
/// Implement: the body of `check_owner(info, expected) -> Result<(), SecurityError>`.
///
/// Rules: `info.owner == expected` gives `Ok(())`. Otherwise `IllegalOwner`.
///
/// Run: `cargo test -p starter l1_1`
///
/// Done when: `l1_1_check_owner` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// Compare the account's *owner* field. Its own `key` is a different thing.
pub fn check_owner(info: &AccountInfo, expected: &Pubkey) -> Result<(), SecurityError> {
    if info.owner == *expected {
        Ok(())
    } else {
        Err(SecurityError::IllegalOwner)
    }
}

/// 1.2 `check_distinct`
///
/// Goal: reject an instruction in which the same account appears twice.
///
/// Concept: if `from` and `to` are the same account, code that reads both balances first and
/// writes them afterwards can double-count or destroy funds.
///
/// Implement: the body of `check_distinct(keys: &[Pubkey]) -> Result<(), SecurityError>`.
///
/// Rules: an empty list or all-different keys give `Ok(())`. Any key that appears twice (not only
/// neighbours: `[A, B, A]`) gives `DuplicateAccount`.
///
/// Run: `cargo test -p starter l1_2` and `cargo test -p starter prop_distinct`
///
/// Done when: `l1_2_check_distinct` and `prop_distinct_matches_set_size` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. `Pubkey` implements `Ord`, `Eq` and `Hash`, so you can put keys in a set.
/// 2. A set that ends up smaller than the list means a duplicate.
pub fn check_distinct(keys: &[Pubkey]) -> Result<(), SecurityError> {
    let mut seen = std::collections::BTreeSet::new();
    if keys.iter().all(|k| seen.insert(*k)) {
        Ok(())
    } else {
        Err(SecurityError::DuplicateAccount)
    }
}

/// 1.3 `fee_amount`
///
/// Goal: compute a fee in basis points, rounded up, without any possibility of overflow.
///
/// Concept: if fees round down, small transfers can pay 0 fee, and an attacker can split a big
/// trade into many dust trades. The protocol rounds in its own favour. 1 bps is 0.01%, so 10,000
/// bps is 100%.
///
/// Implement: the body of `fee_amount(amount: u64, bps: u16) -> Result<u64, SecurityError>`.
///
/// Rules: the result is `ceil(amount * bps / 10_000)`. `bps > 10_000` returns `InvalidArgument`.
/// `fee_amount(u64::MAX, 10_000)` must be `u64::MAX`, not an overflow, and `fee_amount(1, 30)` is
/// `1`, not `0`.
///
/// Run: `cargo test -p starter l1_3` and `cargo test -p starter prop_fee`
///
/// Done when: `l1_3_fee_rounds_up` and `prop_fee_bounds` pass. The property test checks the fee
/// is never more than the amount, never less than the exact value, and less than one unit above
/// it.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. The product `amount * bps` can exceed `u64`. Which wider integer type is available?
/// 2. There is a standard method for integer division that rounds up.
/// 3. Because `bps <= 10_000`, the result always fits back into `u64`.
pub fn fee_amount(amount: u64, bps: u16) -> Result<u64, SecurityError> {
    if bps > 10_000 {
        return Err(SecurityError::InvalidArgument);
    }
    let fee = (amount as u128 * bps as u128).div_ceil(10_000);
    Ok(fee as u64) // fee <= amount, so it fits
}

// ---------------------------------------------------------------- Level 2

/// 2.1 `validate_token_account`
///
/// Goal: check a token account before the instruction trusts it.
///
/// Concept: an attacker can pass a token account for a different mint, or one belonging to
/// somebody else, or a frozen one, and many programs forget to look.
///
/// Implement: the body of `validate_token_account(acc, expected_mint, expected_owner) ->
/// Result<(), SecurityError>`.
///
/// Rules: wrong mint: `MintMismatch`. Wrong owner (the wallet in `acc.owner`, not the program
/// owner): `OwnerMismatch`. Frozen: `AccountFrozen`. Check them in this order if several apply. A
/// good account gives `Ok(())`.
///
/// Run: `cargo test -p starter l2_1`
///
/// Done when: `l2_1_validate_token_account` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// Each rule is one `if` with an early return of the error named above.
pub fn validate_token_account(
    acc: &TokenAccount,
    expected_mint: &Pubkey,
    expected_owner: &Pubkey,
) -> Result<(), SecurityError> {
    if acc.mint != *expected_mint {
        return Err(SecurityError::MintMismatch);
    }
    if acc.owner != *expected_owner {
        return Err(SecurityError::OwnerMismatch);
    }
    if acc.is_frozen {
        return Err(SecurityError::AccountFrozen);
    }
    Ok(())
}

/// 2.2 `transfer_checked`
///
/// Goal: implement an SPL Token `TransferChecked`, including delegates and allowances.
///
/// Concept: this is the real Token program's decision procedure. Knowing it tells you what the
/// Token program already enforces and what your program must still check.
///
/// Implement: the body of `transfer_checked(from, to, authority, mint_key, mint, amount,
/// decimals) -> Result<(), SecurityError>`. It takes the accounts by `&mut`.
///
/// Rules (each is a test case, with the error to return):
///
/// | Situation | Returns |
///
/// | --- | --- |
///
/// | `from` or `to` is not a token account of `mint_key` | `MintMismatch` |
///
/// | `decimals` argument differs from `mint.decimals` | `MintDecimalsMismatch` |
///
/// | `from` or `to` is frozen | `AccountFrozen` |
///
/// | `authority` did not sign (even if it is the right key) | `MissingRequiredSignature` |
///
/// | `authority` is neither the owner of `from` nor its delegate | `OwnerOrDelegateRequired` |
///
/// | `authority` is the delegate and `amount` is above `delegated_amount` | `InsufficientFunds` |
///
/// | `from.amount < amount` | `InsufficientFunds` |
///
/// | `to.amount + amount` would overflow | `Overflow` |
///
/// On success: `from.amount` goes down and `to.amount` up by `amount`. If the delegate moved the
/// funds, `delegated_amount` goes down by `amount` too, and when it reaches `0` the `delegate`
/// field becomes `None`. An owner moving funds does not touch the delegate.
///
/// On any error: both accounts must be exactly as before (the test checks this).
///
/// Run: `cargo test -p starter l2_2` and `cargo test -p starter prop_transfers`
///
/// Done when: `l2_2_transfer_by_owner`, `l2_2_transfer_by_delegate_spends_allowance`,
/// `l2_2_transfer_adversarial` and `prop_transfers_conserve_supply` pass. The property test makes
/// random transfers between three accounts by random signers and checks that total supply is
/// conserved and that a delegate never takes more than its allowance.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. Do all the checks first, then do all the writes. The adversarial test compares both
///    accounts with their previous state after each failure.
/// 2. Work out who the caller is (owner, delegate or neither) before you deal with amounts.
/// 3. Use checked arithmetic for the balances, and decide which error each failed operation maps
///    to.
#[allow(clippy::too_many_arguments)]
pub fn transfer_checked(
    from: &mut TokenAccount,
    to: &mut TokenAccount,
    authority: &AccountInfo,
    mint_key: &Pubkey,
    mint: &Mint,
    amount: u64,
    decimals: u8,
) -> Result<(), SecurityError> {
    if from.mint != *mint_key || to.mint != *mint_key {
        return Err(SecurityError::MintMismatch);
    }
    if decimals != mint.decimals {
        return Err(SecurityError::MintDecimalsMismatch);
    }
    if from.is_frozen || to.is_frozen {
        return Err(SecurityError::AccountFrozen);
    }
    if !authority.is_signer {
        return Err(SecurityError::MissingRequiredSignature);
    }
    let via_delegate = if authority.key == from.owner {
        false
    } else if from.delegate == Some(authority.key) {
        if from.delegated_amount < amount {
            return Err(SecurityError::InsufficientFunds);
        }
        true
    } else {
        return Err(SecurityError::OwnerOrDelegateRequired);
    };
    let new_from = from
        .amount
        .checked_sub(amount)
        .ok_or(SecurityError::InsufficientFunds)?;
    let new_to = to
        .amount
        .checked_add(amount)
        .ok_or(SecurityError::Overflow)?;
    from.amount = new_from;
    to.amount = new_to;
    if via_delegate {
        from.delegated_amount -= amount;
        if from.delegated_amount == 0 {
            from.delegate = None;
        }
    }
    Ok(())
}

/// 2.3 `check_cpi_program`
///
/// Goal: make sure a program you are about to call is one you intended.
///
/// Concept: "arbitrary CPI": if the target program id comes from the caller, an attacker supplies
/// a fake "token program" that reports success and moves nothing.
///
/// Implement: the body of `check_cpi_program(program: &AccountInfo, allowed: &[Pubkey]) ->
/// Result<(), SecurityError>`.
///
/// Rules: `Ok(())` only if the account's key is in `allowed` and the account is executable.
/// Anything else is `ArbitraryCpi`. The test checks the real token program id, the Token-2022 id,
/// an attacker program, and a correct id on a non-executable account.
///
/// Run: `cargo test -p starter l2_3`
///
/// Done when: `l2_3_cpi_target_must_be_allowed_and_executable` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// The check is on the account's `key` (its address), not its `owner`.
pub fn check_cpi_program(program: &AccountInfo, allowed: &[Pubkey]) -> Result<(), SecurityError> {
    if program.executable && allowed.contains(&program.key) {
        Ok(())
    } else {
        Err(SecurityError::ArbitraryCpi)
    }
}

// ---------------------------------------------------------------- Level 3

/// 3.1 `check_sysvar`
///
/// Goal: accept a sysvar account only if it is at the expected address.
///
/// Concept: old programs read the Instructions sysvar by deserializing whatever account was
/// passed. An attacker passed a crafted account with the same layout (the Wormhole bug class).
/// Sysvars are identified by key, never by contents.
///
/// Implement: the body of `check_sysvar(info, expected) -> Result<(), SecurityError>`.
///
/// Rules: `info.key == *expected` gives `Ok(())`. Otherwise `InvalidSysvar`. A fake with the same
/// owner and the same bytes but a different key must be rejected.
///
/// Run: `cargo test -p starter l3_1`
///
/// Done when: `l3_1_sysvar_by_key_not_by_contents` passes.
///
/// Hint (open one at a time, from a nudge to a bigger push):
///
/// Do not look at `data` or `owner`.
pub fn check_sysvar(info: &AccountInfo, expected: &Pubkey) -> Result<(), SecurityError> {
    if info.key == *expected {
        Ok(())
    } else {
        Err(SecurityError::InvalidSysvar)
    }
}

/// Discriminator written by old Anchor versions into closed accounts.
pub const CLOSED_ACCOUNT_DISCRIMINATOR: [u8; 8] = [255; 8];
pub const VAULT_TAG: [u8; 8] = *b"vault___";
pub const VAULT_LEN: usize = 8 + 32;

/// 3.2 `initialize_vault` and `close_account`
///
/// Goal: write the two lifecycle operations safely: initialize exactly once, and close without
/// leaving a revivable account.
///
/// Concept: re-initialization lets a caller overwrite the authority of a live account. A closed
/// account that is merely emptied can be "revived" by a later refund of rent. Old Anchor versions
/// marked closed accounts with eight `0xFF` bytes (`CLOSED_ACCOUNT_DISCRIMINATOR`).
///
/// Implement: two functions.
///   - `initialize_vault(data: &mut [u8], authority: &Pubkey) -> Result<(), SecurityError>`. The
///     data must be exactly `VAULT_LEN` bytes (40). Checks in this order:
///     1. wrong length: `InvalidArgument`;
///     2. starts with `CLOSED_ACCOUNT_DISCRIMINATOR`: `AccountClosed`;
///     3. any other non-zero byte: `AlreadyInitialized`;
///     4. all zero: write `VAULT_TAG` (8 bytes) then the authority's 32 bytes.
///   - `close_account(acc, dest) -> Result<(), SecurityError>`. If `acc` and `dest` are the same
///     account (same `key`), return `DuplicateAccount` and change nothing. Otherwise move all of
///     `acc`'s lamports to `dest` (an overflow is `Overflow`, with nothing changed), zero
///     `acc.data`, and set `acc.owner` to `SYSTEM_PROGRAM_ID`.
///
/// On any error: the data or accounts must be unchanged.
///
/// Run: `cargo test -p starter l3_2` and `cargo test -p starter prop_initialize`
///
/// Done when: `l3_2_initialize_once`, `l3_2_close_account` and `prop_initialize_only_on_zeroed`
/// pass. The property test gives `initialize_vault` random 40-byte buffers: it must succeed only
/// for all-zero data, and must not modify the buffer when it fails.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. The closed-account marker is a special case of "not all zero": the order of your checks
///    decides which error you return.
/// 2. In `close_account`, work out the new `dest` balance before you zero anything.
pub fn initialize_vault(data: &mut [u8], authority: &Pubkey) -> Result<(), SecurityError> {
    if data.len() != VAULT_LEN {
        return Err(SecurityError::InvalidArgument);
    }
    if data[..8] == CLOSED_ACCOUNT_DISCRIMINATOR {
        return Err(SecurityError::AccountClosed);
    }
    if data.iter().any(|&b| b != 0) {
        return Err(SecurityError::AlreadyInitialized);
    }
    data[..8].copy_from_slice(&VAULT_TAG);
    data[8..].copy_from_slice(&authority.0);
    Ok(())
}

/// 3.2 (cont.) Close safely: move every lamport to `dest` (not the same
/// account), zero the data and give the account back to the System Program.
pub fn close_account(acc: &mut AccountInfo, dest: &mut AccountInfo) -> Result<(), SecurityError> {
    if acc.key == dest.key {
        return Err(SecurityError::DuplicateAccount);
    }
    dest.lamports = dest
        .lamports
        .checked_add(acc.lamports)
        .ok_or(SecurityError::Overflow)?;
    acc.lamports = 0;
    acc.data.iter_mut().for_each(|b| *b = 0);
    acc.owner = SYSTEM_PROGRAM_ID;
    Ok(())
}

/// What an instruction handler does with one of its accounts, and which
/// checks it performs on it. 3.3 audits a list of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountUse {
    pub name: &'static str,
    pub role: Role,
    pub mutated: bool,
    pub checks: Checks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// A wallet whose permission the instruction relies on.
    Authority,
    /// Program state the instruction reads and trusts.
    State,
    /// An SPL token account.
    TokenAccount,
    /// A program the instruction CPIs into.
    CpiProgram,
    /// A sysvar the instruction reads.
    Sysvar,
    /// Anything else (e.g. a destination wallet).
    Other,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Checks {
    pub signer: bool,
    pub owner: bool,
    pub key: bool,
    pub mint: bool,
    pub token_owner: bool,
    pub writable: bool,
    pub distinct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Finding {
    MissingSigner(&'static str),
    MissingOwnerCheck(&'static str),
    MissingMintCheck(&'static str),
    MissingTokenOwnerCheck(&'static str),
    ArbitraryCpi(&'static str),
    FakeSysvar(&'static str),
    NotWritable(&'static str),
    PossibleDuplicate(&'static str, &'static str),
}

/// 3.3 `audit`: the audit checklist as code
///
/// Goal: given a description of how an instruction handler uses each of its accounts and which
/// checks it performs, list every missing check as a `Finding`.
///
/// Concept: this is the checklist from the guide, turned into a function. It is the same list you
/// use when you read a real program, and the capstone uses the same list.
///
/// Implement: the body of `audit(accounts: &[AccountUse]) -> Vec<Finding>`. The data types are
/// defined just above it. Each `AccountUse` has a `name`, a `role`, a `mutated` flag, and a
/// `checks` struct of booleans.
///
/// Rules:
///
/// | If the account... | ...and this check is missing | Add finding |
///
/// | --- | --- | --- |
///
/// | role `Authority` | `signer` | `MissingSigner(name)` |
///
/// | role `State` | `owner` | `MissingOwnerCheck(name)` |
///
/// | role `TokenAccount` | `mint` | `MissingMintCheck(name)` |
///
/// | role `TokenAccount` | `token_owner` | `MissingTokenOwnerCheck(name)` |
///
/// | role `CpiProgram` | `key` | `ArbitraryCpi(name)` |
///
/// | role `Sysvar` | `key` | `FakeSysvar(name)` |
///
/// | `mutated` (any role) | `writable` | `NotWritable(name)` |
///
/// | two `mutated` accounts with the **same role** | neither has `distinct` | `PossibleDuplicate(first, second)`, in list order |
///
///   - A `TokenAccount` can produce two findings (mint and token owner).
///   - The result must be sorted (`Finding` derives `Ord`, so `.sort()` works).
///   - A fully-checked handler gives an empty vector (that is `l3_3_audit_clean_handler`).
///   - For the duplicate rule, think of every pair `(i, j)` with `i < j` in the order given. The
///     test has `from` and `to` (both mutated token accounts, no `distinct`), but `vault` (role
///     `State`) and `dest` (role `Other`) are different roles, so they are not a pair.
///
/// Run: `cargo test -p starter l3_3`
///
/// Done when: `l3_3_audit_clean_handler` and `l3_3_audit_finds_every_missing_check` pass.
///
/// Hints (open one at a time, from a nudge to a bigger push):
///
/// 1. One loop over the accounts for the per-account checks, and a separate nested loop (or index
///    pairs) for the duplicate rule.
/// 2. Write the expected findings for the second test on paper first. If you get the same eight
///    findings by hand, the code is just typing.
pub fn audit(accounts: &[AccountUse]) -> Vec<Finding> {
    let mut out = Vec::new();
    for a in accounts {
        let c = &a.checks;
        match a.role {
            Role::Authority if !c.signer => out.push(Finding::MissingSigner(a.name)),
            Role::State if !c.owner => out.push(Finding::MissingOwnerCheck(a.name)),
            Role::TokenAccount => {
                if !c.mint {
                    out.push(Finding::MissingMintCheck(a.name));
                }
                if !c.token_owner {
                    out.push(Finding::MissingTokenOwnerCheck(a.name));
                }
            }
            Role::CpiProgram if !c.key => out.push(Finding::ArbitraryCpi(a.name)),
            Role::Sysvar if !c.key => out.push(Finding::FakeSysvar(a.name)),
            _ => {}
        }
        if a.mutated && !c.writable {
            out.push(Finding::NotWritable(a.name));
        }
    }
    for (i, a) in accounts.iter().enumerate() {
        for b in &accounts[i + 1..] {
            if a.mutated
                && b.mutated
                && a.role == b.role
                && !a.checks.distinct
                && !b.checks.distinct
            {
                out.push(Finding::PossibleDuplicate(a.name, b.name));
            }
        }
    }
    out.sort();
    out
}
