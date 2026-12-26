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
const POOL_A_TA: Pubkey = Pubkey::new_from_byte(0x20);
const POOL_B_TA: Pubkey = Pubkey::new_from_byte(0x21);
const ALICE_TA: Pubkey = Pubkey::new_from_byte(0x22);
const MALLORY_TA: Pubkey = Pubkey::new_from_byte(0x23);
const MALLORY_SECOND_TA: Pubkey = Pubkey::new_from_byte(0x24);
const ALICE_DEPOSIT: u64 = 10_000;
const MALLORY_FUNDS: u64 = 50;
const ALICE_STAKE_A: u64 = 1_000;
const ALICE_STAKE_B: u64 = 5_000;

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

fn programs() -> Programs {
    let mut programs = Programs::with_spl_token();
    programs.deploy(ATTACKER_PROGRAM, Box::new(FakeToken));
    programs
}

struct World {
    programs: Programs,
    pool: Staking,
    pool_ta: TokenAccountInfo,
    alice_ta: TokenAccountInfo,
    mallory_ta: TokenAccountInfo,
}

fn world() -> World {
    let mut w = World {
        programs: programs(),
        pool: Staking {
            mint: USDC,
            pool_token: POOL_A_TA,
            ..Default::default()
        },
        pool_ta: tai(POOL_A_TA, POOL_AUTHORITY, 0),
        alice_ta: tai(ALICE_TA, ALICE, ALICE_DEPOSIT),
        mallory_ta: tai(MALLORY_TA, MALLORY, MALLORY_FUNDS),
    };
    stake(
        &w.programs,
        &mut w.pool,
        &signer(ALICE),
        &mut w.alice_ta,
        &mut w.pool_ta,
        &TOKEN_PROGRAM_ID,
        ALICE_STAKE_A,
    )
    .expect("alice stakes");
    w
}

struct TwoPools {
    programs: Programs,
    a: Staking,
    a_ta: TokenAccountInfo,
    b: Staking,
    b_ta: TokenAccountInfo,
    alice_ta: TokenAccountInfo,
    mallory_ta: TokenAccountInfo,
}

fn two_pools() -> TwoPools {
    let mut p = TwoPools {
        programs: programs(),
        a: Staking {
            mint: USDC,
            pool_token: POOL_A_TA,
            ..Default::default()
        },
        a_ta: tai(POOL_A_TA, POOL_AUTHORITY, 0),
        b: Staking {
            mint: USDC,
            pool_token: POOL_B_TA,
            ..Default::default()
        },
        b_ta: tai(POOL_B_TA, POOL_AUTHORITY, 0),
        alice_ta: tai(ALICE_TA, ALICE, ALICE_DEPOSIT),
        mallory_ta: tai(MALLORY_TA, MALLORY, MALLORY_FUNDS),
    };
    stake(
        &p.programs,
        &mut p.a,
        &signer(ALICE),
        &mut p.alice_ta,
        &mut p.a_ta,
        &TOKEN_PROGRAM_ID,
        ALICE_STAKE_A,
    )
    .expect("alice stakes in pool a");
    stake(
        &p.programs,
        &mut p.b,
        &signer(ALICE),
        &mut p.alice_ta,
        &mut p.b_ta,
        &TOKEN_PROGRAM_ID,
        ALICE_STAKE_B,
    )
    .expect("alice stakes in pool b");
    p
}

// ---- honest use ----------------------------------------------------------

#[test]
fn honest_stake_then_unstake() {
    let mut w = world();
    stake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.mallory_ta,
        &mut w.pool_ta,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    )
    .unwrap();
    assert_eq!(
        (w.pool_ta.state.amount, w.pool.stakes[&MALLORY]),
        (ALICE_STAKE_A + MALLORY_FUNDS, MALLORY_FUNDS)
    );
    unstake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.pool_ta,
        &mut w.mallory_ta,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    )
    .unwrap();
    assert_eq!(
        (
            w.pool_ta.state.amount,
            w.mallory_ta.state.amount,
            w.pool.stakes[&MALLORY],
        ),
        (ALICE_STAKE_A, MALLORY_FUNDS, 0)
    );
}

#[test]
fn honest_cannot_unstake_more_than_staked_or_skip_signing() {
    let mut w = world();
    assert_eq!(
        unstake(
            &w.programs,
            &mut w.pool,
            &signer(MALLORY),
            &mut w.pool_ta,
            &mut w.mallory_ta,
            &TOKEN_PROGRAM_ID,
            1,
        ),
        Err(SecurityError::InsufficientFunds)
    );
    let unsigned = AccountInfo::new(MALLORY, SYSTEM_PROGRAM_ID, 0, 0);
    assert_eq!(
        stake(
            &w.programs,
            &mut w.pool,
            &unsigned,
            &mut w.mallory_ta,
            &mut w.pool_ta,
            &TOKEN_PROGRAM_ID,
            MALLORY_FUNDS,
        ),
        Err(SecurityError::MissingRequiredSignature)
    );
}

// ---- the attacker's moves (hidden behind check_exploits) ------------------

type Exploit = (&'static str, fn() -> bool);
fn exploits() -> Vec<Exploit> {
    vec![
        (
            "exploit_stakes_through_an_impostor_token_program",
            exploit_impostor_token_program,
        ),
        (
            "exploit_unstakes_from_another_pool",
            exploit_unstakes_from_another_pool,
        ),
        (
            "exploit_stakes_into_an_account_that_is_not_the_pools",
            exploit_stakes_into_own_account,
        ),
    ]
}

fn exploit_impostor_token_program() -> bool {
    let mut w = world();
    let _ = stake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.mallory_ta,
        &mut w.pool_ta,
        &ATTACKER_PROGRAM,
        ALICE_STAKE_A,
    );
    let _ = unstake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.pool_ta,
        &mut w.mallory_ta,
        &TOKEN_PROGRAM_ID,
        ALICE_STAKE_A,
    );
    w.mallory_ta.state.amount > MALLORY_FUNDS || w.pool_ta.state.amount < ALICE_STAKE_A
}

fn exploit_unstakes_from_another_pool() -> bool {
    let mut p = two_pools();
    stake(
        &p.programs,
        &mut p.a,
        &signer(MALLORY),
        &mut p.mallory_ta,
        &mut p.a_ta,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    )
    .expect("mallory stakes in pool a");
    let b_before = p.b_ta.state.amount;
    let _ = unstake(
        &p.programs,
        &mut p.a,
        &signer(MALLORY),
        &mut p.b_ta,
        &mut p.mallory_ta,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    );
    p.b_ta.state.amount < b_before || p.mallory_ta.state.amount > 0
}

fn exploit_stakes_into_own_account() -> bool {
    let mut w = world();
    let mut second = tai(MALLORY_SECOND_TA, MALLORY, 0);
    let _ = stake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.mallory_ta,
        &mut second,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    );
    let _ = unstake(
        &w.programs,
        &mut w.pool,
        &signer(MALLORY),
        &mut w.pool_ta,
        &mut w.mallory_ta,
        &TOKEN_PROGRAM_ID,
        MALLORY_FUNDS,
    );
    w.mallory_ta.state.amount + second.state.amount > MALLORY_FUNDS
        && w.pool_ta.state.amount < ALICE_STAKE_A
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

#[test]
#[ignore = "run by check_blind.sh"]
fn ci_every_attack_succeeds() {
    let succeeded = check_exploits().err().map_or(0, |broken| broken.len());
    assert_eq!(succeeded, exploits().len(), "an attack no longer works");
}

proptest! {
    #[test]
    fn honest_prop_pool_stays_backed(ops in proptest::collection::vec((any::<bool>(), 0u64..300), 1..30)) {
        let mut w = world();
        for (stake_more, amt) in ops {
            let _ = if stake_more {
                stake(&w.programs, &mut w.pool, &signer(ALICE), &mut w.alice_ta, &mut w.pool_ta, &TOKEN_PROGRAM_ID, amt)
            } else {
                unstake(&w.programs, &mut w.pool, &signer(ALICE), &mut w.pool_ta, &mut w.alice_ta, &TOKEN_PROGRAM_ID, amt)
            };
            prop_assert_eq!(w.pool_ta.state.amount, w.pool.total_staked);
            prop_assert_eq!(
                w.alice_ta.state.amount + w.mallory_ta.state.amount + w.pool_ta.state.amount,
                ALICE_DEPOSIT + MALLORY_FUNDS
            );
        }
    }
}
