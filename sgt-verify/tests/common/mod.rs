//! Helpers shared by the test files.
#![allow(dead_code)]

use sgt_test_kit::{Attack, SgtCase};
use sgt_verify::{RawAccount, Sgt, SgtError};

pub fn verify(case: &SgtCase) -> Result<Sgt, SgtError> {
    sgt_verify::verify_sgt_raw(
        &case.holder,
        RawAccount {
            address: &case.token_account.address,
            owner: &case.token_account.owner,
            data: &case.token_account.data,
        },
        RawAccount {
            address: &case.mint.address,
            owner: &case.mint.owner,
            data: &case.mint.data,
        },
    )
}

/// The reason each attack must be refused for. Refusing for another reason would
/// mean that the check meant to stop it was never reached.
pub fn expected_error(attack: Attack) -> SgtError {
    match attack {
        Attack::WrongGroup => SgtError::WrongGroup,
        Attack::CopiedAuthorityAndMetadata => SgtError::NotGroupMember,
        Attack::MemberOfAnotherMint => SgtError::MemberMintMismatch,
        Attack::LegacyTokenProgram | Attack::TokenAccountOwnedByAnotherProgram => {
            SgtError::TokenAccountNotToken2022
        }
        Attack::MintOwnedByAnotherProgram => SgtError::MintNotToken2022,
        Attack::EmptyTokenAccount => SgtError::NotHeld,
        Attack::UninitializedTokenAccount | Attack::SwappedAccounts => {
            SgtError::InvalidTokenAccount
        }
        Attack::AnotherHolder => SgtError::WrongHolder,
        Attack::AnotherMint => SgtError::WrongMint,
        Attack::TruncatedMint => SgtError::InvalidMint,
        other => panic!("no expected error for {other:?}"),
    }
}
