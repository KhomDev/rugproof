//! Real transactions executed by the embedded Agave SVM in LiteSVM.
//! These are not a model: the runtime moves lamports, charges fees, enforces
//! rent-exemption on new accounts and rejects bad signatures exactly as a
//! validator would. The assertions below are written against those real rules.
extern crate builtin_basics as b;

use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_signer::Signer;

/// Enough for a 0-data System account to be rent-exempt: 890,880 lamports was
/// the minimum under the original rent. LiteSVM 0.18.3 follows mainnet's lower
/// price and asks for 650,240. A transfer that leaves a new account below the
/// minimum fails with `InsufficientFundsForRent`, so tests that create
/// accounts send at least this much.
const RENT_MIN: u64 = 890_880;

#[test]
fn sysvar_and_blockhash_are_available() {
    let mut svm = LiteSVM::new();
    let _bh = svm.latest_blockhash();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    assert_eq!(
        svm.get_account(&payer.pubkey()).unwrap().lamports,
        1_000_000_000
    );
}

#[test]
fn system_transfer_moves_lamports_and_pays_a_fee() {
    let payer = Keypair::new();
    let mut svm = b::funded_svm(&payer);
    let to = Keypair::new().pubkey();
    let tx = b::signed_transfer(&svm, &payer, &to, RENT_MIN);
    let meta = svm.send_transaction(tx).expect("transfer succeeds");
    // The recipient receives exactly `amount`; the payer also pays the fee.
    assert_eq!(svm.get_account(&to).unwrap().lamports, RENT_MIN);
    assert_eq!(
        svm.get_account(&payer.pubkey()).unwrap().lamports,
        10_000_000_000 - RENT_MIN - meta.fee,
        "payer loses amount + the real fee the runtime charged ({})",
        meta.fee
    );
}

#[test]
fn overdraft_is_rejected_and_no_account_is_created() {
    let payer = Keypair::new();
    let mut svm = b::funded_svm(&payer);
    let to = Keypair::new().pubkey();
    let tx = b::signed_transfer(&svm, &payer, &to, u64::MAX);
    assert!(svm.send_transaction(tx).is_err(), "overdraft must fail");
    assert!(
        svm.get_account(&to).is_none(),
        "a failed transfer must not create the recipient"
    );
}

#[test]
fn sub_rent_transfer_to_a_new_account_is_rejected() {
    let payer = Keypair::new();
    let mut svm = b::funded_svm(&payer);
    let to = Keypair::new().pubkey();
    // 1 lamport is below rent-exemption for a newly created account.
    let tx = b::signed_transfer(&svm, &payer, &to, 1);
    assert!(
        svm.send_transaction(tx).is_err(),
        "the runtime enforces rent-exemption on new accounts"
    );
}

#[test]
fn a_corrupted_signature_is_rejected() {
    let payer = Keypair::new();
    let mut svm = b::funded_svm(&payer);
    let to = Keypair::new().pubkey();
    let mut tx = b::signed_transfer(&svm, &payer, &to, RENT_MIN);
    // Flip a byte in the (otherwise valid) signature: sigverify must reject
    // it before execution, exactly as a validator would.
    tx.signatures[0] = solana_signature::Signature::from([1u8; 64]);
    assert!(
        svm.send_transaction(tx).is_err(),
        "a corrupted signature must fail"
    );
    assert!(svm.get_account(&to).is_none());
}

#[test]
fn many_transfers_conserve_lamports_minus_fees() {
    let payer = Keypair::new();
    let mut svm = b::funded_svm(&payer);
    let start = svm.get_account(&payer.pubkey()).unwrap().lamports;
    let recipients: Vec<Keypair> = (0..5).map(|_| Keypair::new()).collect();
    let mut moved = 0u64;
    let mut fees = 0u64;
    for (i, r) in recipients.iter().enumerate() {
        let amount = RENT_MIN + 100_000 * i as u64;
        let tx = b::signed_transfer(&svm, &payer, &r.pubkey(), amount);
        let meta = svm.send_transaction(tx).expect("transfer succeeds");
        moved += amount;
        fees += meta.fee;
    }
    let end = svm.get_account(&payer.pubkey()).unwrap().lamports;
    assert_eq!(
        start - end,
        moved + fees,
        "every lamport the payer lost is either moved or fees"
    );
}
