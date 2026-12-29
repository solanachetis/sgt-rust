use crate::{
    bytes::{self, MintSpec, TokenSpec},
    genuine, token_2022, Address, SgtCase, TestAccount, LEGACY_TOKEN_PROGRAM, SGT_GROUP,
};

/// A fake or misused SGT that a program must refuse.
///
/// Some fakes cannot exist on mainnet today because Token-2022 refuses to write
/// them. They are here so that a check does not rely on that by accident.
///
/// A missing signature is not an attack on the accounts, so it is not in this list:
/// also call your program with [`genuine`] without the holder's signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Attack {
    /// A mint that is a member of a group created by the attacker.
    WrongGroup,
    /// A mint with the official mint authority and metadata pointer, but no group
    /// entry. Anyone can create this one on mainnet.
    CopiedAuthorityAndMetadata,
    /// A group entry that names the SGT group but describes another mint.
    MemberOfAnotherMint,
    /// A mint and token account of the original SPL Token program.
    LegacyTokenProgram,
    /// An exact copy of an SGT mint, owned by the attacker's program.
    MintOwnedByAnotherProgram,
    /// An exact copy of a token account, owned by the attacker's program.
    TokenAccountOwnedByAnotherProgram,
    /// The account left behind after the SGT moved away.
    EmptyTokenAccount,
    /// A token account that was never initialized.
    UninitializedTokenAccount,
    /// A genuine SGT that belongs to another wallet.
    AnotherHolder,
    /// A genuine SGT mint, with a token account that holds a worthless token.
    AnotherMint,
    /// The mint and the token account in each other's place.
    SwappedAccounts,
    /// A mint cut in the middle of its group entry.
    TruncatedMint,
}

impl Attack {
    /// Every attack in this kit.
    pub const ALL: [Self; 12] = [
        Self::WrongGroup,
        Self::CopiedAuthorityAndMetadata,
        Self::MemberOfAnotherMint,
        Self::LegacyTokenProgram,
        Self::MintOwnedByAnotherProgram,
        Self::TokenAccountOwnedByAnotherProgram,
        Self::EmptyTokenAccount,
        Self::UninitializedTokenAccount,
        Self::AnotherHolder,
        Self::AnotherMint,
        Self::SwappedAccounts,
        Self::TruncatedMint,
    ];

    /// Builds the accounts of this attack, claimed by `holder`.
    ///
    /// Each case starts from a genuine SGT and changes only what the attack is about.
    pub fn build(self, holder: Address) -> SgtCase {
        let mut case = genuine(holder);
        let mint = case.mint.address;
        let token = case.token_account.address;
        match self {
            Self::WrongGroup => {
                case.mint = mint_with(mint, Some((mint, Address::new_unique(), 42)));
            }
            Self::CopiedAuthorityAndMetadata => case.mint = mint_with(mint, None),
            Self::MemberOfAnotherMint => {
                case.mint = mint_with(mint, Some((Address::new_unique(), SGT_GROUP, 42)));
            }
            Self::LegacyTokenProgram => {
                case.mint = TestAccount::new(mint, LEGACY_TOKEN_PROGRAM, bytes::legacy_mint());
                case.token_account = TestAccount::new(
                    token,
                    LEGACY_TOKEN_PROGRAM,
                    TokenSpec::held(mint, holder).to_legacy_bytes(),
                );
            }
            Self::MintOwnedByAnotherProgram => case.mint.owner = Address::new_unique(),
            Self::TokenAccountOwnedByAnotherProgram => {
                case.token_account.owner = Address::new_unique();
            }
            Self::EmptyTokenAccount => {
                case.token_account = token_with(
                    token,
                    TokenSpec {
                        amount: 0,
                        state: bytes::STATE_INITIALIZED,
                        ..TokenSpec::held(mint, holder)
                    },
                );
            }
            Self::UninitializedTokenAccount => {
                case.token_account = token_with(
                    token,
                    TokenSpec {
                        state: bytes::STATE_UNINITIALIZED,
                        ..TokenSpec::held(mint, holder)
                    },
                );
            }
            Self::AnotherHolder => {
                case.token_account =
                    token_with(token, TokenSpec::held(mint, Address::new_unique()));
            }
            Self::AnotherMint => {
                case.token_account =
                    token_with(token, TokenSpec::held(Address::new_unique(), holder));
            }
            Self::SwappedAccounts => {
                core::mem::swap(&mut case.mint, &mut case.token_account);
            }
            Self::TruncatedMint => {
                let len = case.mint.data.len();
                case.mint.data.truncate(len - 20);
            }
        }
        case
    }
}

fn mint_with(address: Address, member: Option<(Address, Address, u64)>) -> TestAccount {
    token_2022(address, MintSpec { member, address }.to_bytes())
}

fn token_with(address: Address, spec: TokenSpec) -> TestAccount {
    token_2022(address, spec.to_bytes())
}
