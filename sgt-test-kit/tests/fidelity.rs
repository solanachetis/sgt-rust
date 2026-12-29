//! The kit must write exactly what mainnet holds.

use sgt_test_kit::{genuine_mint, Address, TOKEN_2022_PROGRAM};

#[test]
fn genuine_mint_is_identical_to_a_mainnet_sgt() {
    // Read from mainnet on 2026-12-29. Member number 20, also used in the tests of
    // the official `@solana-mobile/skr-genesis-token`.
    let mainnet = include_bytes!("../fixtures/sgt_mint.bin");
    let address = Address::from_str_const("5mXbkqKz883aufhAsx3p5Z1NcvD2ppZbdTTznM6oUKLj");

    let mint = genuine_mint(address, 20);

    assert_eq!(mint.data, mainnet);
    assert_eq!(mint.owner, TOKEN_2022_PROGRAM);
    assert_eq!(mint.lamports, 4_022_880);
}
