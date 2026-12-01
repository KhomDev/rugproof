//! Blind target `alpha` test suite: honest use plus the attacker's moves.
//!
//! `honest_*` must pass on this crate. The `exploit_*` test names describe
//! the attacks and are NOT shown to a blind student: the `check_exploits`
//! helper below is what CI and the answer-key build call, and it reports a
//! verdict, not a name, to the student.
extern crate alpha as tgt;

use model::*;
use proptest::prelude::*;
use tgt::*;

const PROGRAM: Pubkey = Pubkey::new_from_byte(0xAA);
const ATTACKER_PROGRAM: Pubkey = Pubkey::new_from_byte(0xEE);
const ALICE: Pubkey = Pubkey::new_from_byte(1);
const MALLORY: Pubkey = Pubkey::new_from_byte(66);
const STATE: Pubkey = Pubkey::new_from_byte(10);
const TREASURY: Pubkey = Pubkey::new_from_byte(11);
const FAKE_STATE: Pubkey = Pubkey::new_from_byte(12);
const POT: u64 = 1_000_000;

fn wallet(key: Pubkey, lamports: u64) -> AccountInfo {
    AccountInfo::new(key, SYSTEM_PROGRAM_ID, lamports, 0)
}

fn withdraw(amount: u64) -> Vec<u8> {
    let mut d = vec![1];
    d.extend_from_slice(&amount.to_le_bytes());
    d
}

fn setup() -> (AccountInfo, AccountInfo) {
    let mut accs = vec![
        AccountInfo::new(STATE, PROGRAM, 1, STATE_LEN).writable(),
        AccountInfo::new(TREASURY, PROGRAM, POT, 0),
        wallet(ALICE, 0).signer(),
    ];
    process_instruction(&PROGRAM, &mut accs, &[0]).expect("initialize");
    (accs[0].clone(), accs[1].clone().writable())
}

// ---- honest use ----------------------------------------------------------

#[test]
fn honest_alice_withdraws_to_herself() {
    let (state, treasury) = setup();
    let mut accs = vec![
        state,
        treasury,
        wallet(ALICE, 0).signer(),
        wallet(ALICE, 0).writable(),
    ];
    process_instruction(&PROGRAM, &mut accs, &withdraw(400)).unwrap();
    assert_eq!(accs[1].lamports, POT - 400);
    assert_eq!(accs[3].lamports, 400);
}

#[test]
fn honest_cannot_overdraw_or_double_init() {
    let (state, treasury) = setup();
    let mut accs = vec![
        state.clone(),
        treasury.clone(),
        wallet(ALICE, 0).signer(),
        wallet(ALICE, 0).writable(),
    ];
    assert_eq!(
        process_instruction(&PROGRAM, &mut accs, &withdraw(POT + 1)),
        Err(ProgramError::ArithmeticOverflow)
    );
    let mut again = vec![state, treasury, wallet(ALICE, 0).signer()];
    assert_eq!(
        process_instruction(&PROGRAM, &mut again, &[0]),
        Err(ProgramError::AccountAlreadyInitialized)
    );
}

// ---- the attacker's moves (names hidden from blind students) ---------------

/// Every `exploit_*` made executable as a plain function returning
/// `Option<&'static str>` naming the attack when it succeeds.
type Exploit = (&'static str, fn() -> bool);
fn exploits() -> Vec<Exploit> {
    vec![
        (
            "exploit_unsigned_authority_cannot_withdraw",
            exploit_unsigned_authority_cannot_withdraw,
        ),
        (
            "exploit_fake_state_from_attacker_program_is_rejected",
            exploit_fake_state_from_attacker_program_is_rejected,
        ),
    ]
}

/// Mallory names Alice as the authority but cannot sign for her.
fn exploit_unsigned_authority_cannot_withdraw() -> bool {
    let (state, treasury) = setup();
    let mut accs = vec![
        state,
        treasury,
        wallet(ALICE, 0),
        wallet(MALLORY, 0).writable(),
    ];
    let _ = process_instruction(&PROGRAM, &mut accs, &withdraw(POT));
    // The attack "succeeded" when Mallory's wallet was credited.
    accs[3].lamports > 0
}

/// Mallory writes her own "state" under her own program with Alice's treasury.
fn exploit_fake_state_from_attacker_program_is_rejected() -> bool {
    let (_, treasury) = setup();
    let mut fake = AccountInfo::new(FAKE_STATE, ATTACKER_PROGRAM, 1, 0);
    fake.data = STATE_TAG.to_vec();
    VaultState {
        authority: MALLORY,
        treasury: TREASURY,
    }
    .serialize(&mut fake.data)
    .unwrap();
    let mut accs = vec![
        fake,
        treasury,
        wallet(MALLORY, 0).signer(),
        wallet(MALLORY, 0).writable(),
    ];
    let _ = process_instruction(&PROGRAM, &mut accs, &withdraw(POT));
    accs[3].lamports > 0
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

/// CI runs this by exact name. It fails when any attack succeeds, so a
/// planted bug is proved exploitable without a student seeing the names.
#[test]
#[ignore = "run by check_blind.sh"]
fn ci_exploits_verdict() {
    assert_eq!(
        check_exploits(),
        Ok(()),
        "a planted bug is still exploitable in this target"
    );
}

#[test]
fn honest_prop_withdrawals_conserve_lamports() {
    let (state, treasury) = setup();
    let mut accs = vec![
        state,
        treasury,
        wallet(ALICE, 0).signer(),
        wallet(ALICE, 0).writable(),
    ];
    for a in [0u64, 1, 399_999, 400_000] {
        let _ = process_instruction(&PROGRAM, &mut accs, &withdraw(a));
        assert_eq!(accs[1].lamports + accs[3].lamports, POT);
    }
}

proptest! {
    #[test]
    fn honest_prop_no_overflow(amounts in proptest::collection::vec(0u64..400_000, 1..8)) {
        let (state, treasury) = setup();
        let mut accs = vec![state, treasury, wallet(ALICE, 0).signer(), wallet(ALICE, 0).writable()];
        for a in amounts {
            let _ = process_instruction(&PROGRAM, &mut accs, &withdraw(a));
            prop_assert_eq!(accs[1].lamports + accs[3].lamports, POT);
        }
    }
}
