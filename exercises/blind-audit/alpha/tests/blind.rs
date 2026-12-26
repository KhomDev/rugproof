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
const BOB: Pubkey = Pubkey::new_from_byte(2);
const MALLORY: Pubkey = Pubkey::new_from_byte(66);
const STATE: Pubkey = Pubkey::new_from_byte(10);
const BANK: Pubkey = Pubkey::new_from_byte(11);
const MALLORY_STATE: Pubkey = Pubkey::new_from_byte(12);
const MALLORY_BANK: Pubkey = Pubkey::new_from_byte(13);
const FAKE_STATE: Pubkey = Pubkey::new_from_byte(14);
const POT: u64 = 1_000_000;

fn wallet(key: Pubkey, lamports: u64) -> AccountInfo {
    AccountInfo::new(key, SYSTEM_PROGRAM_ID, lamports, 0)
}

fn refund(amount: u64) -> Vec<u8> {
    let mut d = vec![1];
    d.extend_from_slice(&amount.to_le_bytes());
    d
}

/// Initialize a desk with `operator` and `bank`. Returns the state account.
fn init_desk(
    state_key: Pubkey,
    operator: Pubkey,
    bank_key: Pubkey,
    bank_lamports: u64,
) -> AccountInfo {
    let mut accs = vec![
        AccountInfo::new(state_key, PROGRAM, 1, DESK_LEN).writable(),
        wallet(operator, 0).signer(),
        AccountInfo::new(bank_key, PROGRAM, bank_lamports, 0),
    ];
    process_instruction(&PROGRAM, &mut accs, &[0]).expect("initialize");
    accs[0].clone()
}

fn setup() -> (AccountInfo, AccountInfo) {
    let state = init_desk(STATE, ALICE, BANK, POT);
    (state, AccountInfo::new(BANK, PROGRAM, POT, 0).writable())
}

// ---- honest use ----------------------------------------------------------

#[test]
fn honest_operator_refunds_a_customer() {
    let (state, bank) = setup();
    let mut accs = vec![
        state,
        bank,
        wallet(ALICE, 0).signer(),
        wallet(BOB, 0).writable(),
    ];
    process_instruction(&PROGRAM, &mut accs, &refund(400)).unwrap();
    assert_eq!(accs[1].lamports, POT - 400);
    assert_eq!(accs[3].lamports, 400);
}

#[test]
fn honest_cannot_overdraw_reinit_or_impersonate() {
    let (state, bank) = setup();
    let mut accs = vec![
        state.clone(),
        bank.clone(),
        wallet(ALICE, 0).signer(),
        wallet(BOB, 0).writable(),
    ];
    assert_eq!(
        process_instruction(&PROGRAM, &mut accs, &refund(POT + 1)),
        Err(ProgramError::ArithmeticOverflow)
    );
    let mut again = vec![
        state.clone(),
        wallet(ALICE, 0).signer(),
        AccountInfo::new(BANK, PROGRAM, POT, 0),
    ];
    assert_eq!(
        process_instruction(&PROGRAM, &mut again, &[0]),
        Err(ProgramError::AccountAlreadyInitialized)
    );
    let mut impostor = vec![
        state,
        bank,
        wallet(MALLORY, 0).signer(),
        wallet(MALLORY, 0).writable(),
    ];
    assert_eq!(
        process_instruction(&PROGRAM, &mut impostor, &refund(1)),
        Err(ProgramError::InvalidAuthority)
    );
}

// ---- the attacker's moves (names hidden from blind students) ---------------

/// Every `exploit_*` made executable as a plain function returning
/// `Option<&'static str>` naming the attack when it succeeds.
type Exploit = (&'static str, fn() -> bool);
fn exploits() -> Vec<Exploit> {
    vec![
        (
            "exploit_forged_desk_state_from_attacker_program",
            exploit_forged_desk_state,
        ),
        (
            "exploit_refunds_from_an_unbound_bank",
            exploit_refunds_from_an_unbound_bank,
        ),
    ]
}

/// Mallory writes a desk state under her own program that names the real
/// bank and herself as operator, then signs a refund to herself.
fn exploit_forged_desk_state() -> bool {
    let (_, real_bank) = setup();
    let mut fake = AccountInfo::new(FAKE_STATE, ATTACKER_PROGRAM, 1, DESK_LEN);
    fake.data = DESK_TAG.to_vec();
    DeskState {
        operator: MALLORY,
        bank: BANK,
    }
    .serialize(&mut fake.data)
    .unwrap();
    let mut accs = vec![
        fake,
        real_bank,
        wallet(MALLORY, 0).signer(),
        wallet(MALLORY, 0).writable(),
    ];
    let _ = process_instruction(&PROGRAM, &mut accs, &refund(POT));
    accs[3].lamports > 0
}

/// Mallory owns a legitimate desk whose bank is her own; she passes the real
/// desk's bank account instead and refunds from it to herself.
fn exploit_refunds_from_an_unbound_bank() -> bool {
    let malory_state = init_desk(MALLORY_STATE, MALLORY, MALLORY_BANK, 1);
    let (_, real_bank) = setup();
    let mut accs = vec![
        malory_state,
        real_bank,
        wallet(MALLORY, 0).signer(),
        wallet(MALLORY, 0).writable(),
    ];
    let _ = process_instruction(&PROGRAM, &mut accs, &refund(POT));
    accs[1].lamports < POT || accs[3].lamports > 0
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
#[ignore = "run by check_blind.sh"]
fn ci_every_attack_succeeds() {
    let succeeded = check_exploits().err().map_or(0, |broken| broken.len());
    assert_eq!(succeeded, exploits().len(), "an attack no longer works");
}

#[test]
fn honest_prop_refunds_conserve_lamports() {
    let (state, bank) = setup();
    let mut accs = vec![
        state,
        bank,
        wallet(ALICE, 0).signer(),
        wallet(BOB, 0).writable(),
    ];
    for a in [0u64, 1, 399_999, 400_000] {
        let _ = process_instruction(&PROGRAM, &mut accs, &refund(a));
        assert_eq!(accs[1].lamports + accs[3].lamports, POT);
    }
}

proptest! {
    #[test]
    fn honest_prop_no_overflow(amounts in proptest::collection::vec(0u64..400_000, 1..8)) {
        let (state, bank) = setup();
        let mut accs = vec![state, bank, wallet(ALICE, 0).signer(), wallet(BOB, 0).writable()];
        for a in amounts {
            let _ = process_instruction(&PROGRAM, &mut accs, &refund(a));
            prop_assert_eq!(accs[1].lamports + accs[3].lamports, POT);
        }
    }
}
