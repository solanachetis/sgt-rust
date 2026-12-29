//! The check on plain data: what is accepted, what is refused, and no panic.

mod common;

use common::{expected_error, verify};
use sgt_test_kit::{genuine, genuine_not_frozen, Address, Attack, TestAccount, TOKEN_2022_PROGRAM};
use sgt_verify::SgtError;

#[test]
fn accepts_a_genuine_sgt_frozen_or_not() {
    let holder = Address::new_unique();
    for case in [genuine(holder), genuine_not_frozen(holder)] {
        let sgt = verify(&case).unwrap();
        assert_eq!(sgt.mint, case.mint.address);
        assert_eq!(sgt.member_number, 42);
    }
}

#[test]
fn accepts_a_mint_read_from_mainnet() {
    let mint = Address::from_str_const("5mXbkqKz883aufhAsx3p5Z1NcvD2ppZbdTTznM6oUKLj");
    let mut case = genuine(Address::new_unique());
    case.token_account =
        sgt_test_kit::genuine_token_account(Address::new_unique(), mint, case.holder);
    case.mint = TestAccount {
        address: mint,
        owner: TOKEN_2022_PROGRAM,
        lamports: 4_022_880,
        data: include_bytes!("../../sgt-test-kit/fixtures/sgt_mint.bin").to_vec(),
    };
    assert_eq!(verify(&case).unwrap().member_number, 20);
}

#[test]
fn accepts_a_token_account_without_extensions() {
    let mut case = genuine(Address::new_unique());
    case.token_account.data.truncate(165);
    assert!(verify(&case).is_ok());
}

#[test]
fn refuses_every_attack_for_the_right_reason() {
    for attack in Attack::ALL {
        let case = attack.build(Address::new_unique());
        assert_eq!(verify(&case), Err(expected_error(attack)), "{attack:?}");
    }
}

#[test]
fn refuses_any_amount_other_than_one() {
    for amount in [0, 2, 1 << 8, u64::MAX] {
        let mut case = genuine(Address::new_unique());
        case.token_account.data[64..72].copy_from_slice(&u64::to_le_bytes(amount));
        assert_eq!(verify(&case), Err(SgtError::NotHeld), "{amount}");
    }
}

#[test]
fn refuses_an_uninitialized_mint() {
    let mut case = genuine(Address::new_unique());
    case.mint.data[45] = 0;
    assert_eq!(verify(&case), Err(SgtError::InvalidMint));
}

/// Token-2022 reads 355 bytes as a multisig, whose content its creator chooses.
#[test]
fn refuses_accounts_of_the_length_of_a_multisig() {
    let mut case = genuine(Address::new_unique());
    case.token_account.data.resize(355, 0);
    assert_eq!(verify(&case), Err(SgtError::InvalidTokenAccount));

    // A group entry right after the account type fits in 355 bytes.
    let mut case = genuine(Address::new_unique());
    let member = case.mint.data.split_off(GROUP_ENTRY);
    case.mint.data.truncate(166);
    case.mint.data.extend(member);
    assert!(
        verify(&case).is_ok(),
        "the same mint is fine at another length"
    );
    case.mint.data.resize(355, 0);
    assert_eq!(verify(&case), Err(SgtError::InvalidMint));
}

/// In a genuine mint, the group entry starts here: type, length, then 72 bytes.
const GROUP_ENTRY: usize = 450 - 76;

#[test]
fn refuses_a_group_entry_of_another_length() {
    for len in [64u16, 71, 73, 80] {
        let mut case = genuine(Address::new_unique());
        case.mint.data.resize(GROUP_ENTRY + 4 + usize::from(len), 0);
        case.mint.data[GROUP_ENTRY + 2..GROUP_ENTRY + 4].copy_from_slice(&len.to_le_bytes());
        assert_eq!(verify(&case), Err(SgtError::InvalidMint), "{len}");
    }
}

/// Token-2022 stops reading at the first empty entry, so the check must stop too.
#[test]
fn ignores_a_group_entry_after_the_end_of_the_extensions() {
    let mut case = genuine(Address::new_unique());
    let entry = case.mint.data.split_off(GROUP_ENTRY);
    case.mint.data.extend([0; 4]);
    case.mint.data.extend(entry);
    assert_eq!(verify(&case), Err(SgtError::NotGroupMember));
}

#[test]
fn refuses_a_mint_cut_at_any_length() {
    let genuine = genuine(Address::new_unique());
    for len in 0..genuine.mint.data.len() {
        let mut case = genuine.clone();
        case.mint.data.truncate(len);
        assert!(verify(&case).is_err(), "{len}");
    }
}

#[test]
fn refuses_a_token_account_shorter_than_its_base() {
    let genuine = genuine(Address::new_unique());
    for len in 0..165 {
        let mut case = genuine.clone();
        case.token_account.data.truncate(len);
        assert_eq!(verify(&case), Err(SgtError::InvalidTokenAccount), "{len}");
    }
}

/// Changes every byte in turn. The result must be a clean answer, never a panic,
/// and every byte that identifies the token must matter.
#[test]
fn survives_any_changed_byte_and_checks_the_ones_that_matter() {
    let genuine = genuine(Address::new_unique());
    // Account type, initialized flag, then the group entry without its number.
    let mint_critical = |at: usize| at == 45 || at == 165 || (374..442).contains(&at);
    // Mint, owner, amount, state, account type.
    let token_critical = |at: usize| at < 72 || at == 108 || at == 165;

    for change in [1u8, 0x80, 0xff] {
        for at in 0..genuine.mint.data.len() {
            let mut case = genuine.clone();
            case.mint.data[at] ^= change;
            let result = verify(&case);
            assert!(!mint_critical(at) || result.is_err(), "mint byte {at}");
        }
        for at in 0..genuine.token_account.data.len() {
            let mut case = genuine.clone();
            case.token_account.data[at] ^= change;
            let result = verify(&case);
            assert!(!token_critical(at) || result.is_err(), "token byte {at}");
        }
    }
}
