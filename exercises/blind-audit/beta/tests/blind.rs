//! Blind target `beta` test suite: honest use plus the attacker's moves.
//!
//! `honest_*` must pass on this crate. The `exploit_*` functions are exposed
//! only through `check_exploits`; a blind student never sees their names.
extern crate beta as tgt;

use model::*;
use proptest::prelude::*;
use tgt::*;

const USDC: Pubkey = Pubkey::new_from_byte(0x0C);
const ALICE: Pubkey = Pubkey::new_from_byte(1);
const MALLORY: Pubkey = Pubkey::new_from_byte(66);
const ATTACKER_PROGRAM: Pubkey = Pubkey::new_from_byte(0xEE);
const VAULT_TA: Pubkey = Pubkey::new_from_byte(0x20);
const ALICE_TA: Pubkey = Pubkey::new_from_byte(0x21);
const MALLORY_TA: Pubkey = Pubkey::new_from_byte(0x22);
const MALLORY_TA2: Pubkey = Pubkey::new_from_byte(0x23);
const ALICE_DEPOSIT: u64 = 1_000;
const MALLORY_FUNDS: u64 = 50;

/// Mallory's "token program": reports success, moves nothing.
struct FakeToken;
impl TokenProgram for FakeToken {
    fn transfer(
        &self,
        _: &mut TokenAccount,
        _: &mut TokenAccount,
        _: &Pubkey,
        _: u64,
    ) -> Result<(), SecurityError> {
        Ok(())
    }
}

fn tai(key: Pubkey, owner: Pubkey, amount: u64) -> TokenAccountInfo {
    TokenAccountInfo {
        key,
        state: TokenAccount {
            mint: USDC,
            owner,
            amount,
            delegate: None,
            delegated_amount: 0,
            is_frozen: false,
        },
    }
}

fn signer(k: Pubkey) -> AccountInfo {
    AccountInfo::new(k, SYSTEM_PROGRAM_ID, 0, 0).signer()
}

struct World {
    programs: Programs,
    vault: Vault,
    vault_ta: TokenAccountInfo,
    alice_ta: TokenAccountInfo,
    mallory_ta: TokenAccountInfo,
}

fn world() -> World {
    let mut programs = Programs::with_spl_token();
    programs.deploy(ATTACKER_PROGRAM, Box::new(FakeToken));
    let mut w = World {
        programs,
        vault: Vault {
            mint: USDC,
            token_account: VAULT_TA,
            ..Default::default()
        },
        vault_ta: tai(VAULT_TA, VAULT_AUTHORITY, 0),
        alice_ta: tai(ALICE_TA, ALICE, ALICE_DEPOSIT),
        mallory_ta: tai(MALLORY_TA, MALLORY, MALLORY_FUNDS),
    };
    deposit(
        &w.programs,
        &mut w.vault,
        &signer(ALICE),
        &mut w.alice_ta,
        &mut w.vault_ta,
        &TOKEN_PROGRAM_ID,
        ALICE_DEPOSIT,
    )
    .expect("alice deposits");
    w
}

fn mallory_cashes_out(w: &mut World) {
    let shares = w.vault.shares.get(&MALLORY).copied().unwrap_or(0);
    let amt = shares.min(w.vault_ta.state.amount);
    let _ = withdraw(
        &w.programs,
        &mut w.vault,
        &signer(MALLORY),
        &mut w.vault_ta,
        &mut w.mallory_ta,
        &TOKEN_PROGRAM_ID,
        amt,
    );
}

fn mallory_richer(w: &World, extra_held: u64) -> bool {
    w.mallory_ta.state.amount + extra_held > MALLORY_FUNDS
        || w.vault_ta.state.amount < w.vault.total_shares
}

// ---- honest use ----------------------------------------------------------

#[test]
fn honest_deposit_then_withdraw() {
    let mut w = world();
    assert_eq!(
        (w.vault_ta.state.amount, w.vault.total_shares),
        (ALICE_DEPOSIT, ALICE_DEPOSIT)
    );
    withdraw(
        &w.programs,
        &mut w.vault,
        &signer(ALICE),
        &mut w.vault_ta,
        &mut w.alice_ta,
        &TOKEN_PROGRAM_ID,
        400,
    )
    .unwrap();
    assert_eq!(
        (
            w.alice_ta.state.amount,
            w.vault_ta.state.amount,
            w.vault.total_shares
        ),
        (400, 600, 600)
    );
}

#[test]
fn honest_cannot_withdraw_more_than_shares() {
    let mut w = world();
    let r = withdraw(
        &w.programs,
        &mut w.vault,
        &signer(MALLORY),
        &mut w.vault_ta,
        &mut w.mallory_ta,
        &TOKEN_PROGRAM_ID,
        1,
    );
    assert_eq!(r, Err(SecurityError::InsufficientFunds));
}

// ---- the attacker's moves (hidden behind check_exploits) ------------------

type Exploit = (&'static str, fn() -> bool);
fn exploits() -> Vec<Exploit> {
    vec![
        (
            "exploit_fake_token_program_mints_no_shares",
            exploit_fake_token_program,
        ),
        (
            "exploit_substituted_vault_token_account_is_rejected",
            exploit_substituted_account,
        ),
    ]
}

fn exploit_fake_token_program() -> bool {
    let mut w = world();
    let _ = deposit(
        &w.programs,
        &mut w.vault,
        &signer(MALLORY),
        &mut w.mallory_ta,
        &mut w.vault_ta,
        &ATTACKER_PROGRAM,
        ALICE_DEPOSIT,
    );
    mallory_cashes_out(&mut w);
    mallory_richer(&w, 0)
}

fn exploit_substituted_account() -> bool {
    let mut w = world();
    let mut decoy = tai(MALLORY_TA2, MALLORY, 0);
    let _ = deposit(
        &w.programs,
        &mut w.vault,
        &signer(MALLORY),
        &mut w.mallory_ta,
        &mut decoy,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    );
    w.mallory_ta.state.amount += std::mem::take(&mut decoy.state.amount);
    for _ in 0..19 {
        let _ = deposit(
            &w.programs,
            &mut w.vault,
            &signer(MALLORY),
            &mut w.mallory_ta,
            &mut decoy,
            &TOKEN_PROGRAM_ID,
            MALLORY_FUNDS,
        );
        w.mallory_ta.state.amount += std::mem::take(&mut decoy.state.amount);
    }
    mallory_cashes_out(&mut w);
    mallory_richer(&w, decoy.state.amount)
}

/// Does this crate resist every attack?
fn check_exploits() -> Result<(), Vec<&'static str>> {
    let broken: Vec<&'static str> = exploits()
        .into_iter()
        .filter(|(_, f)| f())
        .map(|(name, _)| name)
        .collect();
    if broken.is_empty() {
        Ok(())
    } else {
        Err(broken)
    }
}

/// CI runs this by exact name. It fails when any attack succeeds.
#[test]
#[ignore = "run by check_blind.sh"]
fn ci_exploits_verdict() {
    assert_eq!(
        check_exploits(),
        Ok(()),
        "a planted bug is still exploitable in this target"
    );
}

proptest! {
    #[test]
    fn honest_prop_vault_stays_backed(ops in proptest::collection::vec((any::<bool>(), any::<bool>(), 0u64..300), 1..30)) {
        let mut w = world();
        for (alice, dep, amt) in ops {
            let (who, ta) = if alice { (ALICE, &mut w.alice_ta) } else { (MALLORY, &mut w.mallory_ta) };
            let _ = if dep {
                deposit(&w.programs, &mut w.vault, &signer(who), ta, &mut w.vault_ta, &TOKEN_PROGRAM_ID, amt)
            } else {
                withdraw(&w.programs, &mut w.vault, &signer(who), &mut w.vault_ta, ta, &TOKEN_PROGRAM_ID, amt)
            };
            prop_assert_eq!(w.vault_ta.state.amount, w.vault.total_shares);
            prop_assert_eq!(
                w.alice_ta.state.amount + w.mallory_ta.state.amount + w.vault_ta.state.amount,
                ALICE_DEPOSIT + MALLORY_FUNDS
            );
        }
    }
}
