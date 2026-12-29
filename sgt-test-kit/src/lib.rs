//! Seeker Genesis Tokens (SGT) for testing Solana programs: faithful copies that
//! must be accepted, and fakes that must be refused.
//!
//! SGTs only exist on mainnet, so a program that checks them has nothing to test
//! with locally. [`genuine`] builds the same bytes as a mainnet SGT, and
//! [`Attack::ALL`] lists the fakes. The kit does not depend on `sgt-verify`: it can
//! test any SGT check.
//!
//! The fakes do not cover a **missing signature**: also call your program with
//! [`genuine`] without the holder's signature. It must refuse.
//!
//! For tests only. Unofficial: not made or endorsed by Solana Mobile.

mod attack;
mod bytes;

pub use attack::Attack;
pub use solana_address::Address;

use bytes::{MintSpec, TokenSpec};

/// Group that every SGT is a member of. Every SGT's metadata pointer targets it too.
pub const SGT_GROUP: Address =
    Address::from_str_const("GT22s89nU4iWFkNXj1Bw6uYhJJWDRPpShHt4Bk8f99Te");
/// Solana Mobile's authority over every SGT: mint, freeze, close and permanent delegate.
pub const SGT_AUTHORITY: Address =
    Address::from_str_const("GT2zuHVaZQYZSyQMgJPLzvkmyztfyXg2NJunqFp4p3A4");
/// The Token-2022 program.
pub const TOKEN_2022_PROGRAM: Address =
    Address::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
/// The original SPL Token program, which cannot hold an SGT.
pub const LEGACY_TOKEN_PROGRAM: Address =
    Address::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

const ASSOCIATED_TOKEN_PROGRAM: Address =
    Address::from_str_const("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

/// An account ready to be put into a test validator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestAccount {
    /// Address of the account.
    pub address: Address,
    /// Program that owns the account.
    pub owner: Address,
    /// Rent-exempt balance.
    pub lamports: u64,
    /// Data of the account.
    pub data: Vec<u8>,
}

impl TestAccount {
    fn new(address: Address, owner: Address, data: Vec<u8>) -> Self {
        let lamports = (data.len() as u64 + 128) * 6_960;
        Self {
            address,
            owner,
            lamports,
            data,
        }
    }
}

/// What a program receives when `holder` claims to own an SGT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SgtCase {
    /// Wallet that claims to hold the token.
    pub holder: Address,
    /// Account given as the holder's token account.
    pub token_account: TestAccount,
    /// Account given as the SGT mint.
    pub mint: TestAccount,
}

/// A genuine SGT as found on mainnet: **frozen** in its holder's account.
pub fn genuine(holder: Address) -> SgtCase {
    case(holder, bytes::STATE_FROZEN)
}

/// A genuine SGT whose token account is not frozen. It must be accepted too.
pub fn genuine_not_frozen(holder: Address) -> SgtCase {
    case(holder, bytes::STATE_INITIALIZED)
}

fn case(holder: Address, state: u8) -> SgtCase {
    let mint = Address::new_unique();
    let spec = TokenSpec {
        state,
        ..TokenSpec::held(mint, holder)
    };
    SgtCase {
        holder,
        token_account: token_2022(associated_token_address(&holder, &mint), spec.to_bytes()),
        mint: genuine_mint(mint, 42),
    }
}

/// Address of the holder's associated token account, where mainnet SGTs are held.
fn associated_token_address(holder: &Address, mint: &Address) -> Address {
    let seeds = [holder.as_ref(), TOKEN_2022_PROGRAM.as_ref(), mint.as_ref()];
    Address::find_program_address(&seeds, &ASSOCIATED_TOKEN_PROGRAM).0
}

/// The mint of a genuine SGT, byte for byte as on mainnet.
pub fn genuine_mint(address: Address, member_number: u64) -> TestAccount {
    token_2022(
        address,
        MintSpec::genuine(address, member_number).to_bytes(),
    )
}

/// A token account that holds a genuine SGT, frozen as on mainnet.
pub fn genuine_token_account(address: Address, mint: Address, holder: Address) -> TestAccount {
    token_2022(address, TokenSpec::held(mint, holder).to_bytes())
}

fn token_2022(address: Address, data: Vec<u8>) -> TestAccount {
    TestAccount::new(address, TOKEN_2022_PROGRAM, data)
}

#[cfg(feature = "litesvm")]
impl SgtCase {
    /// Puts the mint and the token account into `svm`.
    ///
    /// # Panics
    ///
    /// Panics if LiteSVM refuses an account.
    pub fn install(&self, svm: &mut litesvm::LiteSVM) {
        for account in [&self.mint, &self.token_account] {
            account.install(svm);
        }
    }
}

#[cfg(feature = "litesvm")]
impl TestAccount {
    /// Puts the account into `svm`.
    ///
    /// # Panics
    ///
    /// Panics if LiteSVM refuses the account.
    pub fn install(&self, svm: &mut litesvm::LiteSVM) {
        svm.set_account(
            self.address,
            solana_account::Account {
                lamports: self.lamports,
                data: self.data.clone(),
                owner: self.owner,
                executable: false,
                rent_epoch: u64::MAX,
            },
        )
        .expect("LiteSVM accepts the account");
    }
}
