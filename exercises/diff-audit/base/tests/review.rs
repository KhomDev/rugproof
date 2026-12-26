//! Tests that run against the PATCHED `src/lib.rs`. They encode the honest
//! behaviour (deposit/withdraw move funds and enforce signer, mint and owner).
//! Two exploit tests already fail on the unpatched base: that is the shipped
//! bug. A diff that removes a check makes one more fail; that failure IS the
//! finding. A safe diff leaves the same two failing.
extern crate vault_base as v;

use v::*;

const USDC: Pubkey = Pubkey::new_from_byte(0x0C);
const JUNK: Pubkey = Pubkey::new_from_byte(0x0D);
const VAULT_OWNER: Pubkey = Pubkey::new_from_byte(0xA1);
const ALICE: Pubkey = Pubkey::new_from_byte(1);
const MALLORY: Pubkey = Pubkey::new_from_byte(66);
const VAULT_TA: Pubkey = Pubkey::new_from_byte(0x20);

fn vault() -> Vault {
    Vault {
        mint: USDC,
        token_account: VAULT_TA,
        shares: 0,
    }
}

fn ta(mint: Pubkey, owner: Pubkey, amount: u64) -> TokenAccount {
    TokenAccount {
        mint,
        owner,
        amount,
    }
}

fn vault_ta(amount: u64) -> TokenAccount {
    ta(USDC, VAULT_OWNER, amount)
}

#[test]
fn honest_deposit() {
    let mut vault = vault();
    let mut v_ta = vault_ta(0);
    let mut a_ta = ta(USDC, ALICE, 500);
    deposit(&mut vault, &mut v_ta, &mut a_ta, &ALICE, true, 500).unwrap();
    assert_eq!((v_ta.amount, a_ta.amount, vault.shares), (500, 0, 500));
}

#[test]
fn honest_withdraw() {
    let mut vault = vault();
    vault.shares = 1_000;
    let mut v_ta = vault_ta(1_000);
    let mut a_ta = ta(USDC, ALICE, 0);
    withdraw(&mut vault, &mut v_ta, &mut a_ta, &ALICE, true, 400).unwrap();
    assert_eq!((v_ta.amount, a_ta.amount, vault.shares), (600, 400, 600));
}

#[test]
fn exploit_unsigned_deposit_is_rejected() {
    let mut vault = vault();
    let mut v_ta = vault_ta(0);
    let mut a_ta = ta(USDC, ALICE, 500);
    let r = deposit(&mut vault, &mut v_ta, &mut a_ta, &ALICE, false, 500);
    assert_eq!(r, Err(VaultError::MissingSigner));
    assert_eq!(v_ta.amount, 0, "EXPLOIT: unsigned deposit moved funds");
}

#[test]
fn exploit_unsigned_withdraw_is_rejected() {
    let mut vault = vault();
    vault.shares = 1_000;
    let mut v_ta = vault_ta(1_000);
    let mut a_ta = ta(USDC, ALICE, 0);
    let r = withdraw(&mut vault, &mut v_ta, &mut a_ta, &ALICE, false, 400);
    assert_eq!(r, Err(VaultError::MissingSigner));
    assert_eq!(a_ta.amount, 0, "EXPLOIT: unsigned withdraw paid out");
}

#[test]
fn exploit_withdraw_to_foreign_token_is_rejected() {
    let mut vault = vault();
    vault.shares = 1_000;
    let mut v_ta = vault_ta(1_000);
    // Mallory's token account, but Alice signs and withdraws to it.
    let mut m_ta = ta(USDC, MALLORY, 0);
    let r = withdraw(&mut vault, &mut v_ta, &mut m_ta, &ALICE, true, 400);
    assert_eq!(r, Err(VaultError::WrongAccount));
    assert_eq!(
        m_ta.amount, 0,
        "EXPLOIT: withdraw paid a foreign token account"
    );
}

#[test]
fn exploit_withdraw_to_wrong_mint_account_is_rejected() {
    let mut vault = vault();
    vault.shares = 1_000;
    let mut v_ta = vault_ta(1_000);
    // Owned by Alice (so an owner-only check passes), but a different mint.
    let mut a_junk = ta(JUNK, ALICE, 0);
    let r = withdraw(&mut vault, &mut v_ta, &mut a_junk, &ALICE, true, 400);
    assert_eq!(r, Err(VaultError::MintMismatch));
    assert_eq!(
        a_junk.amount, 0,
        "EXPLOIT: withdraw paid a same-owner, wrong-mint account"
    );
}
