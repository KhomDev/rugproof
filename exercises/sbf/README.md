# Optional real-execution track (LiteSVM)

> **Opt-in.** The main path (guides 00–04 and `exercises/0*`) needs only Rust and a network connection once. This track runs **real Solana transactions** and **real native SBF programs** through the embedded Agave SVM without a validator, but it pulls in the Solana crates and so builds a much larger dependency tree. If you are here to learn the account model and do the exercises, you do not need this folder. The top-level promise — "you only need Rust" — stays true for the main path.

This folder is not a model. The transactions are signed by real keypairs, executed by the real runtime (LiteSVM embeds Agave's SVM crates), and rejected by the real rules (signature verification, rent, fees, program ownership). The custom programs are compiled by the Solana SBF toolchain and loaded as ELF bytes.

## The two suites

```bash
cd exercises/sbf
cargo test -p builtin-basics     # real System transfers, fees, rent, sigverify
cargo test -p sbf-tests          # real SBF programs in LiteSVM (needs the .so files)
```

- **`builtin-basics`** proves the runtime path end to end with the System program, which LiteSVM ships compiled in: a transfer moves lamports, the payer is charged the real fee (`meta.fee`), a new account below rent-exemption is rejected, a corrupted signature is rejected before execution, and N transfers conserve lamports. **6 tests.**
- **`sbf-tests`** deploys four **native SBF programs** built from `programs/`: a counter and a lamport vault, each in a flawed and a fixed version. Every program has honest tests that must pass on both builds, and an exploit test that must succeed on the flawed build and be rejected by the fixed one. One more test shows that the authority of a different vault cannot withdraw from this one. **9 tests.**

| Program | Flaw | Honest use | Exploit |
| --- | --- | --- | --- |
| `counter_flawed` / `counter_fixed` | The stored authority is compared by key but never required to sign | The authority signs and increments | An attacker names the authority without a signature and moves the counter; the fixed build returns `MissingRequiredSignature` |
| `vault_flawed` / `vault_fixed` | Same missing signer check on a program-owned lamport vault | The authority signs and withdraws | An attacker names the authority unsigned and drains the vault to an address they control; the fixed build rejects it |

The tests fund empty accounts with **890,880 lamports**, the original 0-byte rent-exempt minimum. Rent has been cut since, in LiteSVM 0.18.3 (650,240) and further on mainnet, so this is more than enough, not the current minimum.

## Building the SBF programs

The `.so` files are build artifacts and are not committed. Build all four, then run the tests:

```bash
cd exercises/sbf
for p in counter-flawed counter-fixed vault-flawed vault-fixed; do
  cargo build-sbf --manifest-path "programs/$p/Cargo.toml" --sbf-out-dir programs/deploy
done
cargo test -p sbf-tests
```

`cargo build-sbf` comes with the Solana/Agave CLI. On Linux CI the workflow installs the CLI and runs exactly the loop above. The program crates are separate workspaces (each has its own `[workspace]`), so the host workspace does not compile them.

## Versions and toolchain

This workspace has its own [`rust-toolchain.toml`](./rust-toolchain.toml): **Rust 1.97.1**, the `rust-version` declared by **LiteSVM 0.18.3**, the latest release. The repo-wide pin (1.95.0) still applies to the main path; the two are independent.

`litesvm` and the granular `solana-*` majors must move together so `Message`, `Transaction` and `Hash` resolve to one crate version. [`Cargo.toml`](./Cargo.toml) records the exact majors LiteSVM 0.18.3 declares. One transitive pin is deliberate: `solana-loader-v3-interface 8.0.1` pulls wincode 0.5 while the rest of the graph uses 0.6, so the lock selects **8.1.1**. Do not let `cargo update` downgrade it without re-running the tests.

## Windows: the override this workspace needs

On Windows the committed `rust-toolchain.toml` selects the host's default target (MSVC), which fails on a machine without Visual Studio's linker. Use the GNU toolchain exactly as the top-level [Windows setup](../../README.md#windows-setup) describes, but at **1.97.1** for this workspace:

```powershell
rustup toolchain install 1.97.1-x86_64-pc-windows-gnu
rustup override set 1.97.1-x86_64-pc-windows-gnu
```

A `rustup override` for this directory **shadows** the committed `rust-toolchain.toml`; that is why it is not in the file. Check it with `rustup show active-toolchain` (it must print `1.97.1-x86_64-pc-windows-gnu (directory override ...)`). Remove it with `rustup override unset` when you want the file to take over again. If a previous session set an override to 1.95.0, remove it first: directory overrides take precedence over the file, so a stale one silently defeats the 1.97.1 pin.

Building the SBF `.so` files itself is a Linux path in this repo. `cargo build-sbf`'s platform-tools include their own host toolchain; on a GNU-only Windows box the host build scripts fail to link with MSVC's `link.exe`, while on Linux the same command works. The CI job below is the verified build and test run; the tests are written to fail loudly with the exact command if the `.so` files are absent, never to pass silently.

## CI

`.github/workflows/sbf.yml` is separate from `ci.yml`, so the exercise matrix is never slowed down. It runs only when `exercises/sbf/**` (or the workflow itself) changes, or by hand:

- **builtin-basics**: format, clippy, the 6 real-execution tests, and `cargo audit` on Rust 1.97.1.
- **sbf-programs**: installs the **Agave 4.4.2** CLI on `ubuntu-latest` (the pin in [`versions.toml`](../../versions.toml)), builds the four programs with `cargo build-sbf`, then runs `cargo test -p sbf-tests`.

The advisory in [`.cargo/audit.toml`](./.cargo/audit.toml) is a documented `curve25519-dalek` pin in the throwaway-keypair path; the run exits 0.
