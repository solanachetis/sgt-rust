//! The compiled test program, run by LiteSVM. Build it first:
//! `cargo build-sbf --manifest-path test-program/Cargo.toml`

mod common;

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use common::expected_error;
use litesvm::{types::TransactionResult, LiteSVM};
use sgt_test_kit::{genuine, genuine_not_frozen, Address, Attack, SgtCase};
use sgt_verify::SgtError;
use solana_instruction::{error::InstructionError, AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_signer::Signer;
use solana_transaction::Transaction;

struct Program {
    svm: LiteSVM,
    id: Address,
    payer: Keypair,
}

impl Program {
    fn load() -> Self {
        let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target"),
            PathBuf::from,
        );
        let path = target.join("deploy/sgt_test_program.so");
        assert!(
            path.exists(),
            "{} is missing: run `cargo build-sbf --manifest-path test-program/Cargo.toml`",
            path.display()
        );
        assert!(
            modified(&path) >= newest_source(),
            "{} is older than the sources: build it again",
            path.display()
        );
        let mut svm = LiteSVM::new();
        let id = Address::new_unique();
        svm.add_program_from_file(id, path).unwrap();
        let payer = Keypair::new();
        svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
        Self { svm, id, payer }
    }

    fn call(&mut self, case: &SgtCase, holder: &Keypair, signs: bool) -> TransactionResult {
        case.install(&mut self.svm);
        let instruction = Instruction {
            program_id: self.id,
            accounts: vec![
                AccountMeta::new_readonly(case.holder, signs),
                AccountMeta::new_readonly(case.token_account.address, false),
                AccountMeta::new_readonly(case.mint.address, false),
            ],
            data: vec![],
        };
        let mut signers = vec![&self.payer];
        if signs {
            signers.push(holder);
        }
        let transaction = Transaction::new_signed_with_payer(
            &[instruction],
            Some(&self.payer.pubkey()),
            &signers,
            self.svm.latest_blockhash(),
        );
        self.svm.send_transaction(transaction)
    }
}

fn modified(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

/// When the code of the test program last changed. Testing an old build would
/// hide a mistake made since.
fn newest_source() -> SystemTime {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    ["sgt-verify/src", "test-program/src"]
        .iter()
        .flat_map(|dir| fs::read_dir(crates.join(dir)).unwrap())
        .map(|file| modified(&file.unwrap().path()))
        .max()
        .unwrap()
}

fn assert_refused(result: TransactionResult, expected: SgtError, what: &str) {
    let error = result.expect_err(what).err;
    assert_eq!(
        error,
        solana_transaction::TransactionError::InstructionError(
            0,
            InstructionError::Custom(expected.code())
        ),
        "{what}"
    );
}

#[test]
fn accepts_genuine_sgts() {
    let mut program = Program::load();
    let holder = Keypair::new();
    for case in [
        genuine(holder.pubkey()),
        genuine_not_frozen(holder.pubkey()),
    ] {
        let done = program.call(&case, &holder, true).unwrap();
        println!(
            "compute units, whole program: {}",
            done.compute_units_consumed
        );
        assert!(done.compute_units_consumed < 5_000);
    }
}

#[test]
fn refuses_every_attack() {
    let mut program = Program::load();
    let holder = Keypair::new();
    for attack in Attack::ALL {
        let case = attack.build(holder.pubkey());
        let result = program.call(&case, &holder, true);
        assert_refused(result, expected_error(attack), &format!("{attack:?}"));
    }
}

/// Anyone can pass someone else's wallet and SGT: only the signature stops them.
#[test]
fn refuses_a_genuine_sgt_whose_holder_did_not_sign() {
    let mut program = Program::load();
    let holder = Keypair::new();
    let result = program.call(&genuine(holder.pubkey()), &holder, false);
    assert_refused(result, SgtError::MissingHolderSignature, "no signature");
}
