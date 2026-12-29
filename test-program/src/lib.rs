//! Smallest program that calls `sgt-verify`. Only used by the tests: do not deploy it.

// The entrypoint macro generates unsafe code.
#![allow(unsafe_code, missing_docs)]

use solana_account_info::AccountInfo;
use solana_address::Address;
use solana_program_error::{ProgramError, ProgramResult};

solana_program_entrypoint::entrypoint!(process_instruction);

/// Accounts: holder, token account, mint.
fn process_instruction(
    _program: &Address,
    accounts: &[AccountInfo],
    _data: &[u8],
) -> ProgramResult {
    let [holder, token_account, mint] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };
    sgt_verify::verify_sgt_signer(holder, token_account, mint)?;
    Ok(())
}
