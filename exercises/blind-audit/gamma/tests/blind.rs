//! Blind target `gamma` test suite: honest use plus the attacker's moves.
//!
//! `check_exploits` reports whether every `exploit_*` attempt was rejected.
//! A blind student sees only that verdict, never the individual test names.
extern crate gamma as tgt;

use model::*;
use tgt::*;

const PROGRAM: Pubkey = Pubkey::new_from_byte(0xAA);
const ALICE: Pubkey = Pubkey::new_from_byte(1);
const MALLORY: Pubkey = Pubkey::new_from_byte(66);
const COUNTER: Pubkey = Pubkey::new_from_byte(10);

fn counter(authority: Pubkey, count: u64, lamports: u64) -> AccountInfo {
    let mut c = AccountInfo::new(COUNTER, PROGRAM, lamports, COUNTER_LEN).writable();
    let mut data = COUNTER_DISCRIMINATOR.to_vec();
    Counter { authority, count }.serialize(&mut data).unwrap();
    c.data = data;
    c
}

fn count(acc: &AccountInfo) -> u64 {
    Counter::try_from_slice(&acc.data[8..]).unwrap().count
}

// ---- honest use ----------------------------------------------------------

#[test]
fn honest_increment_by_owner() {
    let mut c = counter(ALICE, 0, 1_000_000);
    increment(
        &PROGRAM,
        &mut c,
        &AccountInfo::new(ALICE, SYSTEM_PROGRAM_ID, 0, 0).signer(),
        5,
    )
    .unwrap();
    assert_eq!(count(&c), 5);
}

#[test]
fn honest_rejects_wrong_authority_and_overflow() {
    let mut c = counter(ALICE, 0, 1_000_000);
    assert_eq!(
        increment(
            &PROGRAM,
            &mut c,
            &AccountInfo::new(MALLORY, SYSTEM_PROGRAM_ID, 0, 0).signer(),
            1
        ),
        Err(ProgramError::InvalidAuthority)
    );
    let mut maxed = counter(ALICE, u64::MAX, 1_000_000);
    assert_eq!(
        increment(
            &PROGRAM,
            &mut maxed,
            &AccountInfo::new(ALICE, SYSTEM_PROGRAM_ID, 0, 0).signer(),
            1
        ),
        Err(ProgramError::ArithmeticOverflow)
    );
}

// ---- the attacker's moves (all must be rejected by a correct crate) --------

type Exploit = (&'static str, fn() -> bool);
fn exploits() -> Vec<Exploit> {
    vec![
        (
            "exploit_unsigned_authority_cannot_increment",
            exploit_unsigned,
        ),
        ("exploit_wrong_owner_state_is_rejected", exploit_wrong_owner),
    ]
}

fn exploit_unsigned() -> bool {
    let mut c = counter(ALICE, 0, 1_000_000);
    let mut unsigned = AccountInfo::new(ALICE, SYSTEM_PROGRAM_ID, 0, 0);
    unsigned.is_signer = false;
    // Attack "succeeds" if the count moved despite no signature.
    let _ = increment(&PROGRAM, &mut c, &unsigned, 1);
    count(&c) != 0
}

fn exploit_wrong_owner() -> bool {
    let mut c = counter(MALLORY, 0, 1_000_000);
    c.owner = Pubkey::new_from_byte(0xEE);
    let _ = increment(
        &PROGRAM,
        &mut c,
        &AccountInfo::new(MALLORY, SYSTEM_PROGRAM_ID, 0, 0).signer(),
        1,
    );
    count(&c) != 0
}

/// A correct target returns `Ok(())` here.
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

/// CI runs this by exact name. It passes when every attack is rejected.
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
