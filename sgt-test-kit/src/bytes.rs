//! Writes Token-2022 mints and token accounts byte by byte.

use crate::{Address, SGT_AUTHORITY, SGT_GROUP};

pub(crate) const STATE_UNINITIALIZED: u8 = 0;
pub(crate) const STATE_INITIALIZED: u8 = 1;
pub(crate) const STATE_FROZEN: u8 = 2;

const BASE_LEN: usize = 165;
const IMMUTABLE_OWNER: u16 = 7;

/// The variable parts of an SGT-like mint. Everything else is as on mainnet.
pub(crate) struct MintSpec {
    /// Mint, group and number written in the group entry, if there is one.
    pub member: Option<(Address, Address, u64)>,
    pub address: Address,
}

impl MintSpec {
    pub fn genuine(address: Address, member_number: u64) -> Self {
        Self {
            member: Some((address, SGT_GROUP, member_number)),
            address,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let authority = SGT_AUTHORITY.as_array().as_slice();
        let mut data = legacy_mint();
        data.resize(BASE_LEN, 0);
        data.push(1); // account type: mint

        let mut extension = |kind: u16, value: Vec<u8>| {
            data.extend_from_slice(&kind.to_le_bytes());
            data.extend_from_slice(&(value.len() as u16).to_le_bytes());
            data.extend_from_slice(&value);
        };
        extension(18, [authority, SGT_GROUP.as_array()].concat()); // metadata pointer
        extension(12, authority.to_vec()); // permanent delegate
        extension(3, authority.to_vec()); // mint close authority
        if let Some((mint, group, number)) = &self.member {
            extension(22, [authority, self.address.as_array()].concat()); // group member pointer
            extension(
                23, // token group member
                [
                    mint.as_array(),
                    group.as_array(),
                    number.to_le_bytes().as_slice(),
                ]
                .concat(),
            );
        }
        data
    }
}

/// The 82 base bytes of an SGT mint, which are also a complete legacy SPL Token mint.
pub(crate) fn legacy_mint() -> Vec<u8> {
    let authority = SGT_AUTHORITY.as_array().as_slice();
    [
        &1u32.to_le_bytes(), // mint authority is set
        authority,
        &1u64.to_le_bytes(), // supply
        &[0],                // decimals
        &[1],                // is initialized
        &1u32.to_le_bytes(), // freeze authority is set
        authority,
    ]
    .concat()
}

pub(crate) struct TokenSpec {
    pub mint: Address,
    pub owner: Address,
    pub amount: u64,
    pub state: u8,
}

impl TokenSpec {
    pub fn held(mint: Address, owner: Address) -> Self {
        Self {
            mint,
            owner,
            amount: 1,
            state: STATE_FROZEN,
        }
    }

    /// Token-2022 account with the `ImmutableOwner` extension, as every SGT account has.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = self.to_legacy_bytes();
        data.push(2); // account type: token account
        data.extend_from_slice(&IMMUTABLE_OWNER.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data
    }

    /// Legacy SPL Token account.
    pub fn to_legacy_bytes(&self) -> Vec<u8> {
        let mut data = vec![0; BASE_LEN];
        data[..32].copy_from_slice(self.mint.as_array());
        data[32..64].copy_from_slice(self.owner.as_array());
        data[64..72].copy_from_slice(&self.amount.to_le_bytes());
        data[108] = self.state;
        data
    }
}
