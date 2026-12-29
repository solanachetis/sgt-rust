# sgt-rust

[![CI](https://github.com/solanachetis/sgt-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/solanachetis/sgt-rust/actions/workflows/ci.yml)

Checks **inside a Solana program** that a wallet holds a **Seeker Genesis Token (SGT)**, the token minted once per Solana Seeker phone.

- **`sgt-verify`**: the on-chain check. `no_std`, no unsafe code, three small Solana dependencies.
- **`sgt-test-kit`**: a faithful SGT and 12 fakes, to test any SGT check locally. SGTs only exist on mainnet.

**Unofficial.** A community library, not made or endorsed by Solana Mobile. Not audited. Not on crates.io yet.

For Kotlin and Android, see [`sgt-kotlin`](https://github.com/solanachetis/sgt-kotlin).

## Install

In the `Cargo.toml` of your program:

```toml
[dependencies]
sgt-verify = { git = "https://github.com/solanachetis/sgt-rust", tag = "v0.1.0" }

[dev-dependencies]
sgt-test-kit = { git = "https://github.com/solanachetis/sgt-rust", tag = "v0.1.0", features = ["litesvm"] }
```

Leave out `features = ["litesvm"]` if you test with something else.

## Use it

With Anchor (tested with 1.2.2):

```rust
let sgt = sgt_verify::verify_sgt_signer(
    &ctx.accounts.holder,            // Signer
    &ctx.accounts.sgt_token_account, // UncheckedAccount
    &ctx.accounts.sgt_mint,          // UncheckedAccount
)?;
```

Without Anchor, pass the three `AccountInfo`. To allow something once per Seeker, derive a PDA from `sgt.mint`, not from the wallet.

`verify_sgt` and `verify_sgt_raw` do the same check **without the signature**. Token accounts are public: with these two, your program must check that the holder signed.

## What it checks

1. The holder signed.
2. The mint and the token account are owned by Token-2022 and initialized.
3. The token account is for this mint, belongs to the holder and holds exactly 1 token. Frozen or not.
4. The mint is a member of the SGT group `GT22s89nU4iWFkNXj1Bw6uYhJJWDRPpShHt4Bk8f99Te`, and the group entry describes this very mint.

## Why these checks

Read on mainnet on 2026-12-29: a sample of 54 SGTs, from member 263 to member 122187. The mint kept in `sgt-test-kit/fixtures` is another one, member 20.

- **Every held SGT was frozen** in its token account (52 of 52; the 2 others had left the account). A program that refuses frozen accounts refuses real Seekers.
- **The mint authority and the metadata pointer prove nothing.** Anyone can create a mint that shows the official addresses there. `sgt-verify/tests/token_2022.rs` does it with the real Token-2022 program, and the check refuses the result.
- **Group membership does.** Token-2022 only writes it when the group's authority signs. The same file tests that it refuses otherwise.

The official TypeScript package also requires the metadata pointer to target the group. This crate does not: it adds no proof, and a change there would lock real Seekers out of programs that cannot be upgraded.

## Limits

- **Solana Mobile keeps control of every SGT.** Its authority is permanent delegate, freeze authority and close authority: it can move or burn them. Use an SGT to limit something to once per device, never as the key to funds.
- An SGT shows that the wallet holds the token now. It does not show that a person is unique: one person can own several Seekers.
- The group address is a constant. If Solana Mobile starts a second group, this crate needs an update.

## Test your own check

```rust
use sgt_test_kit::{genuine, genuine_not_frozen, Attack};

for case in [genuine(holder), genuine_not_frozen(holder)] {
    case.install(&mut svm); // LiteSVM, with the `litesvm` feature
    // call your program: it must accept
}
for attack in Attack::ALL {
    attack.build(holder).install(&mut svm);
    // call your program: it must refuse
}
```

**These cases do not cover a missing signature.** Also call your program with `genuine(holder)` without the holder's signature: it must refuse.

Without LiteSVM, each case gives plain accounts: address, owner, lamports and data. `holder` must sign the transaction, so use a keypair of your test.

## Run the tests

On Linux, with the Solana tools:

```bash
cargo build-sbf --manifest-path test-program/Cargo.toml
cargo test --workspace
```

Build again after each change: the tests refuse to run an outdated program.

Tested with `cargo-build-sbf` 4.1.0, LiteSVM 0.18.6 and Token-2022 11.0.0. The whole test program uses about 1,100 compute units per call.

Also tried on 2026-12-29 with a real Seeker: a transaction signed by its wallet, showing its own SGT, was accepted by the test program in LiteSVM. The check has not been run by a program deployed on mainnet.

## License

[Apache-2.0](LICENSE). Copyright 2026 SolanaChetis.
