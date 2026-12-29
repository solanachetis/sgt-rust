//! Attempts to forge an SGT with the real Token-2022 program, run by LiteSVM, and
//! proof that the kit writes the same bytes as that program.

mod common;

use common::verify;
use litesvm::{types::TransactionResult, LiteSVM};
use sgt_test_kit::{
    genuine_mint, genuine_token_account, Address, SgtCase, TestAccount, SGT_AUTHORITY, SGT_GROUP,
    TOKEN_2022_PROGRAM,
};
use sgt_verify::SgtError;
use solana_instruction::{error::InstructionError, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_system_interface::instruction::create_account;
use solana_transaction::{Transaction, TransactionError};
use spl_token_2022_interface::{
    extension::{group_member_pointer, metadata_pointer, ExtensionType},
    instruction as token,
    state::{Account, Mint},
};
use spl_token_group_interface::{error::TokenGroupError, instruction::initialize_member};

const T22: Address = TOKEN_2022_PROGRAM;

struct World {
    svm: LiteSVM,
    attacker: Keypair,
}

impl World {
    /// `check_signatures: false` lets the test act as Solana Mobile, without its key.
    fn new(check_signatures: bool) -> Self {
        let mut svm = LiteSVM::new().with_sigverify(check_signatures);
        let attacker = Keypair::new();
        svm.airdrop(&attacker.pubkey(), 10_000_000_000).unwrap();
        // The SGT group itself, read from mainnet on 2026-12-29.
        TestAccount {
            address: SGT_GROUP,
            owner: T22,
            lamports: 5_080_800,
            data: include_bytes!("../../sgt-test-kit/fixtures/sgt_group.bin").to_vec(),
        }
        .install(&mut svm);
        Self { svm, attacker }
    }

    /// Sends with every signature this test has. Others stay empty.
    fn send(&mut self, instructions: &[Instruction], signers: &[&Keypair]) -> TransactionResult {
        let payer = self.attacker.pubkey();
        let blockhash = self.svm.latest_blockhash();
        let message = Message::new_with_blockhash(instructions, Some(&payer), &blockhash);
        let mut transaction = Transaction::new_unsigned(message);
        let signers: Vec<_> = [&self.attacker]
            .into_iter()
            .chain(signers.iter().copied())
            .collect();
        transaction.partial_sign(&signers, blockhash);
        self.svm.send_transaction(transaction)
    }

    /// Creates a mint that shows every official address, as anyone can.
    /// Its real mint authority is `mint_authority`.
    fn create_mint(&mut self, mint: &Keypair, mint_authority: &Address) {
        let address = mint.pubkey();
        let space = ExtensionType::try_calculate_account_len::<Mint>(&[
            ExtensionType::MetadataPointer,
            ExtensionType::PermanentDelegate,
            ExtensionType::MintCloseAuthority,
            ExtensionType::GroupMemberPointer,
        ])
        .unwrap();
        // Enough rent for the group entry, which makes the account grow later.
        let lamports = self.svm.minimum_balance_for_rent_exemption(450);
        let payer = self.attacker.pubkey();
        let official = Some(SGT_AUTHORITY);
        let instructions = [
            create_account(&payer, &address, lamports, space as u64, &T22),
            metadata_pointer::instruction::initialize(&T22, &address, official, Some(SGT_GROUP))
                .unwrap(),
            token::initialize_permanent_delegate(&T22, &address, &SGT_AUTHORITY).unwrap(),
            token::initialize_mint_close_authority(&T22, &address, official.as_ref()).unwrap(),
            group_member_pointer::instruction::initialize(&T22, &address, official, Some(address))
                .unwrap(),
            token::initialize_mint2(&T22, &address, mint_authority, official.as_ref(), 0).unwrap(),
        ];
        self.send(&instructions, &[mint]).unwrap();
    }

    /// Creates the holder's account and puts the only token in it.
    fn mint_one(&mut self, mint: &Address, holder: &Address, authority: &Address) -> Address {
        let account = Keypair::new();
        let address = account.pubkey();
        let space =
            ExtensionType::try_calculate_account_len::<Account>(&[ExtensionType::ImmutableOwner])
                .unwrap();
        let lamports = self.svm.minimum_balance_for_rent_exemption(space);
        let payer = self.attacker.pubkey();
        let instructions = [
            create_account(&payer, &address, lamports, space as u64, &T22),
            token::initialize_immutable_owner(&T22, &address).unwrap(),
            token::initialize_account3(&T22, &address, mint, holder).unwrap(),
            token::mint_to(&T22, mint, &address, authority, &[], 1).unwrap(),
        ];
        self.send(&instructions, &[&account]).unwrap();
        address
    }

    fn read(&self, address: Address) -> TestAccount {
        let account = self.svm.get_account(&address).unwrap();
        TestAccount {
            address,
            owner: account.owner,
            lamports: account.lamports,
            data: account.data,
        }
    }
}

fn join_group(mint: &Address, mint_authority: &Address, group_authority: &Address) -> Instruction {
    initialize_member(
        &T22,
        mint,
        mint,
        mint_authority,
        &SGT_GROUP,
        group_authority,
    )
}

/// Follows Solana Mobile's steps with the real program, then compares with the kit.
#[test]
fn the_kit_writes_the_same_bytes_as_token_2022() {
    let mut world = World::new(false);
    let holder = Address::new_unique();
    let mint = Keypair::new();
    world.create_mint(&mint, &SGT_AUTHORITY);
    let mint = mint.pubkey();
    world
        .send(&[join_group(&mint, &SGT_AUTHORITY, &SGT_AUTHORITY)], &[])
        .unwrap();
    let token_account = world.mint_one(&mint, &holder, &SGT_AUTHORITY);
    let freeze = token::freeze_account(&T22, &token_account, &mint, &SGT_AUTHORITY, &[]).unwrap();
    world.send(&[freeze], &[]).unwrap();

    let case = SgtCase {
        holder,
        token_account: world.read(token_account),
        mint: world.read(mint),
    };
    let sgt = verify(&case).unwrap();
    assert_eq!(case.mint.data, genuine_mint(mint, sgt.member_number).data);
    assert_eq!(
        case.token_account.data,
        genuine_token_account(token_account, mint, holder).data
    );
}

/// The forgery that fools a check of the mint authority and metadata pointer.
#[test]
fn a_mint_with_copied_official_addresses_can_be_forged_and_is_refused() {
    let mut world = World::new(true);
    let attacker = world.attacker.pubkey();
    let mint = Keypair::new();
    world.create_mint(&mint, &attacker);
    let mint = mint.pubkey();
    let token_account = world.mint_one(&mint, &attacker, &attacker);
    // Handing the mint over needs no signature from its new authority.
    let hand_over = token::set_authority(
        &T22,
        &mint,
        Some(&SGT_AUTHORITY),
        token::AuthorityType::MintTokens,
        &attacker,
        &[],
    )
    .unwrap();
    world.send(&[hand_over], &[]).unwrap();

    let case = SgtCase {
        holder: attacker,
        token_account: world.read(token_account),
        mint: world.read(mint),
    };
    let genuine = genuine_mint(mint, 1).data;
    assert_eq!(
        case.mint.data[..82],
        genuine[..82],
        "same authorities and supply"
    );
    assert_eq!(
        case.mint.data[166..234],
        genuine[166..234],
        "same metadata pointer"
    );
    assert_eq!(verify(&case), Err(SgtError::NotGroupMember));
}

#[test]
fn token_2022_refuses_a_group_member_without_the_group_authority() {
    let mut world = World::new(true);
    let attacker = world.attacker.pubkey();
    let mint = Keypair::new();
    world.create_mint(&mint, &attacker);
    let mint = mint.pubkey();

    // Signing with one's own key as group authority.
    let result = world.send(&[join_group(&mint, &attacker, &attacker)], &[]);
    assert_eq!(
        result.unwrap_err().err,
        TransactionError::InstructionError(
            0,
            InstructionError::Custom(TokenGroupError::IncorrectUpdateAuthority as u32)
        )
    );

    // Naming the real authority, marked as not having signed.
    let mut unsigned = join_group(&mint, &attacker, &SGT_AUTHORITY);
    for account in &mut unsigned.accounts {
        account.is_signer &= account.pubkey != SGT_AUTHORITY;
    }
    let result = world.send(&[unsigned], &[]);
    assert_eq!(
        result.unwrap_err().err,
        TransactionError::InstructionError(0, InstructionError::MissingRequiredSignature)
    );

    // Naming the real authority as signer, without its signature.
    let result = world.send(&[join_group(&mint, &attacker, &SGT_AUTHORITY)], &[]);
    assert_eq!(result.unwrap_err().err, TransactionError::SignatureFailure);

    // None of these attempts changed the mint.
    assert!(world.read(mint).data.len() < 450);
}
