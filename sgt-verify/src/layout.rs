//! Reads the few Token-2022 fields the check needs, without the full Token-2022 crate.
//!
//! Every read is bounds-checked, so malformed data gives an error and never a panic.

use crate::SgtError;

/// Length of a token account without extensions. Accounts with extensions, mints
/// included, are padded to this length, then hold one account type byte.
const BASE_LEN: usize = 165;
/// Length of a multisig, whose bytes are chosen by its creator. Token-2022 never
/// reads an account of this length as a mint or a token account.
const MULTISIG_LEN: usize = 355;
const ACCOUNT_TYPE_MINT: u8 = 1;
const ACCOUNT_TYPE_TOKEN: u8 = 2;

const TOKEN_OWNER: usize = 32;
const TOKEN_AMOUNT: usize = 64;
const TOKEN_STATE: usize = 108;
const STATE_INITIALIZED: u8 = 1;
/// Genuine SGTs sit frozen in their holder's account, so frozen must be accepted.
const STATE_FROZEN: u8 = 2;

const MINT_IS_INITIALIZED: usize = 45;
const EXTENSION_NONE: u16 = 0;
const EXTENSION_TOKEN_GROUP_MEMBER: u16 = 23;
const TOKEN_GROUP_MEMBER_LEN: usize = 72;

pub(crate) struct TokenAccount<'a> {
    pub mint: &'a [u8; 32],
    pub owner: &'a [u8; 32],
    pub amount: u64,
}

pub(crate) struct GroupMember<'a> {
    pub mint: &'a [u8; 32],
    pub group: &'a [u8; 32],
    pub number: u64,
}

pub(crate) fn read_token_account(data: &[u8]) -> Result<TokenAccount<'_>, SgtError> {
    parse_token_account(data).ok_or(SgtError::InvalidTokenAccount)
}

fn parse_token_account(data: &[u8]) -> Option<TokenAccount<'_>> {
    let right_type = match data.len() {
        BASE_LEN => true,
        MULTISIG_LEN => false,
        _ => data.get(BASE_LEN) == Some(&ACCOUNT_TYPE_TOKEN),
    };
    let state = *data.get(TOKEN_STATE)?;
    if !right_type || !matches!(state, STATE_INITIALIZED | STATE_FROZEN) {
        return None;
    }
    Some(TokenAccount {
        mint: array(data, 0)?,
        owner: array(data, TOKEN_OWNER)?,
        amount: u64::from_le_bytes(*array(data, TOKEN_AMOUNT)?),
    })
}

pub(crate) fn read_group_member(data: &[u8]) -> Result<GroupMember<'_>, SgtError> {
    if data.len() == MULTISIG_LEN
        || data.get(BASE_LEN) != Some(&ACCOUNT_TYPE_MINT)
        || data[MINT_IS_INITIALIZED] != 1
    {
        return Err(SgtError::InvalidMint);
    }

    // Extensions follow as type (u16), length (u16), value.
    let mut at = BASE_LEN + 1;
    while let (Some(kind), Some(len)) = (array(data, at), array(data, at + 2)) {
        let start = at + 4;
        let end = start + usize::from(u16::from_le_bytes(*len));
        match u16::from_le_bytes(*kind) {
            EXTENSION_NONE => break,
            EXTENSION_TOKEN_GROUP_MEMBER => {
                return data
                    .get(start..end)
                    .and_then(parse_group_member)
                    .ok_or(SgtError::InvalidMint);
            }
            _ => at = end,
        }
    }
    Err(SgtError::NotGroupMember)
}

fn parse_group_member(value: &[u8]) -> Option<GroupMember<'_>> {
    if value.len() != TOKEN_GROUP_MEMBER_LEN {
        return None;
    }
    Some(GroupMember {
        mint: array(value, 0)?,
        group: array(value, 32)?,
        number: u64::from_le_bytes(*array(value, 64)?),
    })
}

fn array<const N: usize>(data: &[u8], at: usize) -> Option<&[u8; N]> {
    data.get(at..at.checked_add(N)?)?.try_into().ok()
}
