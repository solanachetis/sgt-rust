use core::fmt;

use solana_program_error::ProgramError;

/// Why an account pair was refused.
///
/// Converts to `ProgramError::Custom(SgtError::CODE_BASE + n)`, `n` being the
/// number of the variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SgtError {
    /// The holder did not sign the instruction.
    MissingHolderSignature = 0,
    /// The token account is not owned by the Token-2022 program.
    TokenAccountNotToken2022 = 1,
    /// The mint is not owned by the Token-2022 program.
    MintNotToken2022 = 2,
    /// The account given as token account is not an initialized token account.
    InvalidTokenAccount = 3,
    /// The account given as mint is not an initialized mint with extensions.
    InvalidMint = 4,
    /// The token account is for another mint.
    WrongMint = 5,
    /// The token account belongs to another wallet.
    WrongHolder = 6,
    /// The token account does not hold exactly one token.
    NotHeld = 7,
    /// The mint is not a member of any group.
    NotGroupMember = 8,
    /// The mint is a member of another group.
    WrongGroup = 9,
    /// The group entry describes another mint.
    MemberMintMismatch = 10,
}

impl SgtError {
    /// First custom error code of this crate: the letters `SGT`, then a zero byte.
    pub const CODE_BASE: u32 = 0x5347_5400;

    /// Custom program error code of this error.
    pub const fn code(self) -> u32 {
        Self::CODE_BASE + self as u32
    }
}

impl fmt::Display for SgtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingHolderSignature => "the holder did not sign",
            Self::TokenAccountNotToken2022 => "the token account is not owned by Token-2022",
            Self::MintNotToken2022 => "the mint is not owned by Token-2022",
            Self::InvalidTokenAccount => "not an initialized token account",
            Self::InvalidMint => "not an initialized mint with extensions",
            Self::WrongMint => "the token account is for another mint",
            Self::WrongHolder => "the token account belongs to another wallet",
            Self::NotHeld => "the token account does not hold exactly one token",
            Self::NotGroupMember => "the mint is not a member of any group",
            Self::WrongGroup => "the mint is a member of another group",
            Self::MemberMintMismatch => "the group entry describes another mint",
        })
    }
}

impl core::error::Error for SgtError {}

impl From<SgtError> for ProgramError {
    fn from(error: SgtError) -> Self {
        Self::Custom(error.code())
    }
}
