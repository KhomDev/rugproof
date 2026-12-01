# Optional real-execution track (LiteSVM)

> **Opt-in.** The main path (guides 00–04 and `exercises/0*`) needs only Rust and a network connection once. This track runs **real Solana transactions** through the embedded Agave SVM without a validator, but it pulls in the Solana crates and so builds a much larger dependency tree. If you are here to learn the account model and do the exercises, you do not need this folder. The top-level promise — "you only need Rust" — stays true for the main path.

This folder is the home for running real `solana_*` code and, where the toolchain allows, real **SBF** programs. It is not a model: the transactions below are signed by real keypairs, executed by the real runtime (LiteSVM embeds Agave's SVM crates), and rejected by the real rules (signature verification, rent, fees).

```bash
cd exercises/sbf
cargo test -p builtin-basics   # real transfers, fees, rent and sigverify
```

## What runs here today

`builtin-basics` proves the runtime path end to end with the **System program**, which LiteSVM ships compiled in:

- a System transfer moves lamports between keypairs;
- the payer is charged the runtime's real fee (the test asserts against `meta.fee`, not a guess);
- a transfer that would leave a new account below rent-exemption is rejected (`InsufficientFundsForRent`);
- a transaction with a corrupted signature is rejected before execution;
- N transfers conserve lamports: everything the payer loses is either moved or fees.

`cargo test` output: **6 tests, all against real Agave execution.**

## What is verified to build, and what is not (read this)

The repo pins **Rust 1.95.0** in [`rust-toolchain.toml`](../../rust-toolchain.toml). Every Solana/LiteSVM version below was checked against **crates.io and the GitHub releases API on 2026-12-01**, and the ones that do not build on 1.95.0 are listed with the exact error so you can see the constraint rather than trust a claim. The repo-wide pins (Anchor, Agave, Rust) live in [`versions.toml`](../../versions.toml), which a monthly workflow checks; the LiteSVM pin is tracked there too.

| Component | Version chosen | Why this one | Verified |
| --- | --- | --- | --- |
| **LiteSVM** | `0.16.0` | Newest release whose Agave deps compile on rustc **1.95.0**. `0.17.0`/`0.18.x` require rustc **1.97.1** (`solana-*` 4.3/4.4 MSRV); `0.15.2` has a hard compile error against its pinned Agave (E0026/E0027). | builds + runs ✔ |
| `solana-message` / `solana-transaction` | `4.2` / `4.1` | The exact majors LiteSVM `0.16.0` depends on. Using `solana-sdk` instead pulls a second `solana-transaction` major and breaks `send_transaction`. | ✔ |
| `solana-system-interface` | `3` | System-program instructions (`transfer`). | ✔ |
| Latest released (for reference) | LiteSVM `0.18.3` (crates.io), Agave `v4.4.2` (GitHub, 2026-11-27), Anchor `v1.2.2` (GitHub, 2026-10-28) | The *current* releases, which need rustc ≥1.97.1 and so cannot build under this repo's pin. | not buildable on 1.95.0 |

### SBF custom programs are out of scope on a Windows dev box, and here is exactly why

The exercises would be stronger with two capstones (the 01 treasury and the 03 share vault) rebuilt as real programs with a flawed and a fixed version, each with `honest_*` and `exploit_*` tests in LiteSVM. Testing a **custom** program (one whose `process_instruction` you wrote) in LiteSVM requires **SBF ELF bytes**: LiteSVM's `add_program` loads a compiled `.so`, it cannot run a host-native Rust function. Producing those bytes needs `cargo build-sbf`. On this machine that fails for two independent, verified reasons:

1. `cargo build-sbf` bundles **platform-tools v1.43**, whose `cargo` is **1.79.0**. That cargo cannot parse edition-2024 crates, so the build dies with `feature edition2024 is required ... this version of Cargo (1.79.0)`. Current platform-tools is **v1.58** (GitHub releases, 2026-10-11), a 555 MB Windows download.
2. SBF cross-compilation on Windows is not a supported path in the same way as Linux/macOS; the toolchain expects a host `rustc` matching the platform-tools release, and downloading/extracting the 555 MB toolchain repeatedly timed out here.

`solana-program-test`, the alternative "run my program in-process" harness, is not a fallback either: it pulls Agave `4.4.2` transitively, which requires rustc **1.98.1**.

**So, per the task's own instruction, no SBF job is faked and none is added to CI.** The `builtin-basics` job below exercises real execution with the builtins LiteSVM ships; a real-program track needs the SBF toolchain, which is described above rather than pretended.

### If you have a working SBF toolchain (Linux/macOS, or a Windows box with platform-tools v1.58 and a matching rustc)

```bash
# once, in a shell where `cargo build-sbf --version` prints a platform-tools v1.5x
cargo build-sbf                      # produces target/deploy/<program>.so
```

Then a LiteSVM test would do:

```rust,ignore
// ignore: needs a compiled .so from `cargo build-sbf`, which this repo cannot build on Windows CI
let mut svm = LiteSVM::new();
svm.add_program_from_file(program_id, "target/deploy/my_program.so").unwrap();
```

That test is deliberately **not** committed as a passing test: it would fail everywhere the `.so` is absent, which is every CI run this repo has. A test that only passes on the author's machine is worse than no test.

## CI

`.github/workflows/ci.yml` has a **separate** `sbf` job that runs only when files under `exercises/sbf/**` change (or on `workflow_dispatch`), so the existing exercise matrix is not slowed down. It runs `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, and `cargo audit` for this workspace only.

## Toolchain note

This workspace has its own [`rust-toolchain.toml`](./rust-toolchain.toml) pinning 1.95.0, same as the repo. On Windows without MSVC, use the GNU toolchain exactly as the top-level [Windows setup](../../README.md#windows-setup) describes; the LiteSVM tests were verified there.
