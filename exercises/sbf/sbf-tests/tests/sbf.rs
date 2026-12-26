//! Real native SBF programs executed by LiteSVM's embedded Agave runtime.
//!
//! The four `.so` files are produced by `cargo build-sbf` (see the workspace
//! README); the tests read them from `programs/deploy/`. Each program has a
//! flawed and a fixed build, so every test below is one of:
//!
//!   * honest behaviour, which must work on both builds, or
//!   * the attacker's move, which must succeed on the flawed build and be
//!     rejected by the fixed one.
//!
//! Nothing here is a model: the transactions are signed by real keypairs and
//! executed as SBF bytecode by the real runtime.

use std::path::PathBuf;

use litesvm::LiteSVM;
use solana_account::Account;
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;

const COUNTER_TAG: [u8; 8] = *b"counter_";
const VAULT_TAG: [u8; 8] = *b"vault___";
const RENT_EXEMPT_0: u64 = 890_880;
const COUNTER_PROGRAM: u8 = 0xC1;
const COUNTER_FIXED_PROGRAM: u8 = 0xC2;
const VAULT_PROGRAM: u8 = 0xC3;
const VAULT_FIXED_PROGRAM: u8 = 0xC4;

fn address(byte: u8) -> Address {
    Address::new_from_array([byte; 32])
}

fn program_bytes(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../programs/deploy")
        .join(format!("{name}.so"));
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read {}: {e}\nBuild the SBF programs first:\n  \
             cargo build-sbf --manifest-path programs/{name}/Cargo.toml \
             --sbf-out-dir programs/deploy",
            path.display()
        )
    })
}

fn deploy(name: &str, program_id: Address) -> LiteSVM {
    let mut svm = LiteSVM::new();
    svm.add_program(program_id, &program_bytes(name))
        .expect("add SBF program");
    svm
}

fn fund(svm: &mut LiteSVM, key: &Keypair) {
    svm.airdrop(&key.pubkey(), RENT_EXEMPT_0).expect("airdrop");
}

fn send(svm: &mut LiteSVM, payer: &Keypair, signers: &[&Keypair], ix: Instruction) -> bool {
    let message = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(signers, message, svm.latest_blockhash());
    svm.send_transaction(tx).is_ok()
}

// ---- counter -------------------------------------------------------------

fn counter_state(authority: Address, count: u64) -> Vec<u8> {
    let mut data = COUNTER_TAG.to_vec();
    data.extend_from_slice(authority.as_ref());
    data.extend_from_slice(&count.to_le_bytes());
    data
}

struct Counter {
    svm: LiteSVM,
    program_id: Address,
    payer: Keypair,
    alice: Keypair,
    state: Address,
}

fn counter(name: &str, program_byte: u8) -> Counter {
    let program_id = address(program_byte);
    let mut svm = deploy(name, program_id);
    let payer = Keypair::new();
    let alice = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000)
        .expect("airdrop payer");
    fund(&mut svm, &alice);
    let state = address(0x11);
    svm.set_account(
        state,
        Account {
            lamports: 2_000_000,
            data: counter_state(alice.pubkey(), 0),
            owner: program_id,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("set counter state");
    Counter {
        svm,
        program_id,
        payer,
        alice,
        state,
    }
}

fn increment(
    program_id: Address,
    state: Address,
    authority: Address,
    amount: u64,
    authority_signer: bool,
) -> Instruction {
    let mut data = vec![1u8];
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(state, false),
            AccountMeta::new_readonly(authority, authority_signer),
        ],
        data,
    }
}

fn count(c: &Counter) -> u64 {
    let data = &c.svm.get_account(&c.state).expect("counter exists").data;
    u64::from_le_bytes(data[40..48].try_into().unwrap())
}

#[test]
fn honest_counter_increments_on_flawed_build() {
    let mut c = counter("counter_flawed", COUNTER_PROGRAM);
    let ix = increment(c.program_id, c.state, c.alice.pubkey(), 5, true);
    assert!(send(&mut c.svm, &c.payer, &[&c.payer, &c.alice], ix));
    assert_eq!(count(&c), 5);
}

#[test]
fn honest_counter_increments_on_fixed_build() {
    let mut c = counter("counter_fixed", COUNTER_FIXED_PROGRAM);
    let ix = increment(c.program_id, c.state, c.alice.pubkey(), 5, true);
    assert!(send(&mut c.svm, &c.payer, &[&c.payer, &c.alice], ix));
    assert_eq!(count(&c), 5);
}

#[test]
fn exploit_unsigned_authority_increments_the_flawed_counter() {
    let mut c = counter("counter_flawed", COUNTER_PROGRAM);
    // Alice is named as the authority but does not sign; the payer's
    // transaction is the only signature.
    let ix = increment(c.program_id, c.state, c.alice.pubkey(), 5, false);
    assert!(
        send(&mut c.svm, &c.payer, &[&c.payer], ix),
        "the flawed program should accept the unsigned authority"
    );
    assert_eq!(count(&c), 5, "the attacker moved Alice's counter");
}

#[test]
fn exploit_unsigned_authority_is_rejected_by_the_fixed_counter() {
    let mut c = counter("counter_fixed", COUNTER_FIXED_PROGRAM);
    let ix = increment(c.program_id, c.state, c.alice.pubkey(), 5, false);
    assert!(
        !send(&mut c.svm, &c.payer, &[&c.payer], ix),
        "the fixed program must reject an unsigned authority"
    );
    assert_eq!(count(&c), 0);
}

// ---- lamport vault -------------------------------------------------------

fn vault_state(authority: Address, vault: Address) -> Vec<u8> {
    let mut data = VAULT_TAG.to_vec();
    data.extend_from_slice(authority.as_ref());
    data.extend_from_slice(vault.as_ref());
    data
}

struct Vault {
    svm: LiteSVM,
    program_id: Address,
    payer: Keypair,
    alice: Keypair,
    state: Address,
    vault: Address,
    destination: Keypair,
}

fn vault(name: &str, program_byte: u8) -> Vault {
    let program_id = address(program_byte);
    let mut svm = deploy(name, program_id);
    let payer = Keypair::new();
    let alice = Keypair::new();
    let destination = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000)
        .expect("airdrop payer");
    fund(&mut svm, &alice);
    fund(&mut svm, &destination);
    let state = address(0x21);
    let vault = address(0x22);
    svm.set_account(
        state,
        Account {
            lamports: 2_000_000,
            data: vault_state(alice.pubkey(), vault),
            owner: program_id,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("set vault state");
    svm.set_account(
        vault,
        Account {
            lamports: 1_000_000,
            data: vec![],
            owner: program_id,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("set vault account");
    Vault {
        svm,
        program_id,
        payer,
        alice,
        state,
        vault,
        destination,
    }
}

fn withdraw(
    program_id: Address,
    state: Address,
    vault: Address,
    authority: Address,
    destination: Address,
    amount: u64,
    authority_signer: bool,
) -> Instruction {
    let mut data = vec![1u8];
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new_readonly(state, false),
            AccountMeta::new(vault, false),
            AccountMeta::new_readonly(authority, authority_signer),
            AccountMeta::new(destination, false),
        ],
        data,
    }
}

fn lamports(svm: &LiteSVM, address: &Address) -> u64 {
    svm.get_account(address).expect("account exists").lamports
}

#[test]
fn honest_vault_withdraws_on_flawed_build() {
    let mut v = vault("vault_flawed", VAULT_PROGRAM);
    let ix = withdraw(
        v.program_id,
        v.state,
        v.vault,
        v.alice.pubkey(),
        v.destination.pubkey(),
        400,
        true,
    );
    assert!(send(&mut v.svm, &v.payer, &[&v.payer, &v.alice], ix));
    assert_eq!(lamports(&v.svm, &v.vault), 999_600);
    assert_eq!(
        lamports(&v.svm, &v.destination.pubkey()),
        RENT_EXEMPT_0 + 400
    );
}

#[test]
fn honest_vault_withdraws_on_fixed_build() {
    let mut v = vault("vault_fixed", VAULT_FIXED_PROGRAM);
    let ix = withdraw(
        v.program_id,
        v.state,
        v.vault,
        v.alice.pubkey(),
        v.destination.pubkey(),
        400,
        true,
    );
    assert!(send(&mut v.svm, &v.payer, &[&v.payer, &v.alice], ix));
    assert_eq!(lamports(&v.svm, &v.vault), 999_600);
    assert_eq!(
        lamports(&v.svm, &v.destination.pubkey()),
        RENT_EXEMPT_0 + 400
    );
}

#[test]
fn exploit_unsigned_withdraw_drains_the_flawed_vault() {
    let mut v = vault("vault_flawed", VAULT_PROGRAM);
    // Alice is named as the authority but only the attacker's payer signs.
    let ix = withdraw(
        v.program_id,
        v.state,
        v.vault,
        v.alice.pubkey(),
        v.destination.pubkey(),
        400,
        false,
    );
    assert!(
        send(&mut v.svm, &v.payer, &[&v.payer], ix),
        "the flawed program should accept the unsigned authority"
    );
    assert_eq!(lamports(&v.svm, &v.vault), 999_600);
    assert_eq!(
        lamports(&v.svm, &v.destination.pubkey()),
        RENT_EXEMPT_0 + 400,
        "the attacker's destination was paid"
    );
}

#[test]
fn exploit_unsigned_withdraw_is_rejected_by_the_fixed_vault() {
    let mut v = vault("vault_fixed", VAULT_FIXED_PROGRAM);
    let ix = withdraw(
        v.program_id,
        v.state,
        v.vault,
        v.alice.pubkey(),
        v.destination.pubkey(),
        400,
        false,
    );
    assert!(
        !send(&mut v.svm, &v.payer, &[&v.payer], ix),
        "the fixed program must reject an unsigned authority"
    );
    assert_eq!(lamports(&v.svm, &v.vault), 1_000_000);
    assert_eq!(lamports(&v.svm, &v.destination.pubkey()), RENT_EXEMPT_0);
}

#[test]
fn exploit_authority_of_another_vault_is_rejected_by_the_fixed_vault() {
    let mut v = vault("vault_fixed", VAULT_FIXED_PROGRAM);
    let mallory = Keypair::new();
    fund(&mut v.svm, &mallory);
    // Mallory controls a genuine state account, but for a different vault.
    let mallory_state = address(0x31);
    v.svm
        .set_account(
            mallory_state,
            Account {
                lamports: 2_000_000,
                data: vault_state(mallory.pubkey(), address(0x32)),
                owner: v.program_id,
                executable: false,
                rent_epoch: 0,
            },
        )
        .expect("set mallory's vault state");
    let ix = withdraw(
        v.program_id,
        mallory_state,
        v.vault,
        mallory.pubkey(),
        v.destination.pubkey(),
        400,
        true,
    );
    assert!(
        !send(&mut v.svm, &v.payer, &[&v.payer, &mallory], ix),
        "a vault must only obey its own authority"
    );
    assert_eq!(lamports(&v.svm, &v.vault), 1_000_000);
}
