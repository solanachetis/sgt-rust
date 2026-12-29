//! Checks inside a Solana program that a wallet holds a Seeker Genesis Token (SGT).
//!
//! An SGT is a Token-2022 mint that is a member of the SGT group. Token-2022 only
//! writes a `TokenGroupMember` entry when the group's update authority signs, so
//! membership is what proves a genuine SGT. The mint authority and the metadata
//! pointer prove nothing: anyone can create a mint that shows the official
//! addresses there.
//!
//! Use [`verify_sgt_signer`] unless you already check the holder's signature.
//!
//! Unofficial: not made or endorsed by Solana Mobile.

#![no_std]

mod error;
mod layout;

pub use error::SgtError;

use solana_account_info::AccountInfo;
use solana_address::Address;
use solana_program_error::ProgramError;

/// Group that every Seeker Genesis Token is a member of, on mainnet.
pub const SGT_GROUP: Address =
    Address::from_str_const("GT22s89nU4iWFkNXj1Bw6uYhJJWDRPpShHt4Bk8f99Te");

/// The Token-2022 program, which owns every SGT mint and token account.
pub const TOKEN_2022_PROGRAM: Address =
    Address::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

/// A Seeker Genesis Token that passed every check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sgt {
    /// Mint of the token. There is one per Seeker: use it, not the wallet, as the
    /// key of anything that must happen once per device.
    pub mint: Address,
    /// Position of the token in the SGT group.
    pub member_number: u64,
}

/// An account as plain data, for programs that do not use [`AccountInfo`].
#[derive(Clone, Copy, Debug)]
pub struct RawAccount<'a> {
    /// Address of the account.
    pub address: &'a Address,
    /// Program that owns the account.
    pub owner: &'a Address,
    /// Data of the account.
    pub data: &'a [u8],
}

/// Requires that `holder` signed the instruction and holds a Seeker Genesis Token.
///
/// `token_account` is the holder's token account and `mint` is the SGT mint.
pub fn verify_sgt_signer(
    holder: &AccountInfo,
    token_account: &AccountInfo,
    mint: &AccountInfo,
) -> Result<Sgt, ProgramError> {
    if !holder.is_signer {
        return Err(SgtError::MissingHolderSignature.into());
    }
    verify_sgt(holder.key, token_account, mint)
}

/// Requires that `holder` holds a Seeker Genesis Token.
///
/// **This does not check that `holder` signed.** Token accounts are public, so
/// without a signature anyone can pass someone else's wallet and SGT. Prefer
/// [`verify_sgt_signer`].
pub fn verify_sgt(
    holder: &Address,
    token_account: &AccountInfo,
    mint: &AccountInfo,
) -> Result<Sgt, ProgramError> {
    let token_data = token_account.try_borrow_data()?;
    let mint_data = mint.try_borrow_data()?;
    let sgt = verify_sgt_raw(
        holder,
        RawAccount {
            address: token_account.key,
            owner: token_account.owner,
            data: &token_data,
        },
        RawAccount {
            address: mint.key,
            owner: mint.owner,
            data: &mint_data,
        },
    )?;
    Ok(sgt)
}

/// Same check as [`verify_sgt`], on plain data.
///
/// **This does not check that `holder` signed.**
pub fn verify_sgt_raw(
    holder: &Address,
    token_account: RawAccount,
    mint: RawAccount,
) -> Result<Sgt, SgtError> {
    // Without these two checks, any program could present a copy of the right bytes.
    if *token_account.owner != TOKEN_2022_PROGRAM {
        return Err(SgtError::TokenAccountNotToken2022);
    }
    if *mint.owner != TOKEN_2022_PROGRAM {
        return Err(SgtError::MintNotToken2022);
    }

    let token = layout::read_token_account(token_account.data)?;
    if token.mint != mint.address.as_array() {
        return Err(SgtError::WrongMint);
    }
    if token.owner != holder.as_array() {
        return Err(SgtError::WrongHolder);
    }
    if token.amount != 1 {
        return Err(SgtError::NotHeld);
    }

    let member = layout::read_group_member(mint.data)?;
    if member.group != SGT_GROUP.as_array() {
        return Err(SgtError::WrongGroup);
    }
    if member.mint != mint.address.as_array() {
        return Err(SgtError::MemberMintMismatch);
    }
    Ok(Sgt {
        mint: *mint.address,
        member_number: member.number,
    })
}
