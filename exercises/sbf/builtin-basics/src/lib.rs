//! Real-execution track: run genuine Solana transactions in LiteSVM.
//!
//! This crate proves the opt-in track's runtime path works with REAL
//! transactions — actual `solana_message::Message`s signed by actual keypairs,
//! executed by the embedded Agave SVM — without a validator, a network, or an
//! SBF build. It uses the System program (a builtin), which is all that ships
//! in the LiteSVM binary without compiled `.so` program bytes.
//!
//! The custom-program path (deploying a `process_instruction` you wrote and
//! calling it) needs SBF ELF bytes from `cargo build-sbf`; see `README.md`
//! in this workspace for why that build is out of scope on this machine and
//! exactly which commands to run where it is available.
//!
//! Local toy only: no real addresses, no network, nothing to deploy.

use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_system_interface::instruction::transfer;
use solana_transaction::Transaction;

/// A fresh LiteSVM with a funded payer, for tests and examples.
pub fn funded_svm(payer: &Keypair) -> LiteSVM {
    let mut svm = LiteSVM::new();
    svm.airdrop(&payer.pubkey(), 10_000_000_000)
        .expect("airdrop");
    svm
}

/// Build a signed transfer from `from` to `to` for `lamports`, stamped with
/// the SVM's latest blockhash.
pub fn signed_transfer(
    svm: &LiteSVM,
    from: &Keypair,
    to: &solana_address::Address,
    lamports: u64,
) -> Transaction {
    let ix = transfer(&from.pubkey(), to, lamports);
    let msg = Message::new(&[ix], Some(&from.pubkey()));
    Transaction::new(&[from], msg, svm.latest_blockhash())
}
