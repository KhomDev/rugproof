<p align="center">
  <img src="./assets/rugproof-banner.jpg" alt="Rugproof: Rust → Solana → Exploits" width="100%">
</p>

<h1 align="center">Rugproof</h1>

<p align="center">
  <b>From Rust basics to code that can't be rugged.</b><br>
  A free, open Solana security path in five guides: Rust, the Solana account model, Anchor, auditing, and real-world exploits.
</p>

<p align="center">
  <a href="https://github.com/KhomDev/rugproof/actions/workflows/ci.yml"><img src="https://github.com/KhomDev/rugproof/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/code-MITNC--1.1-blue" alt="Code: MITNC-1.1"></a>
  <a href="./LICENSE-CONTENT"><img src="https://img.shields.io/badge/text-MITNC--1.1-blue" alt="Text: MITNC-1.1"></a>
</p>

<p align="center">
  <img src="./assets/rugproof-banner.gif" alt="Animated terminal banner: cargo run --bin rugproof" width="100%">
</p>

---

Most Solana security material assumes you already read Rust fluently and already think in accounts, signers and PDAs. Rugproof doesn't. It starts with the Rust you actually need, shows every Solana concept as the code it really is, takes Anchor apart macro by macro, walks into the Agave runtime, and ends with the bug classes and real incidents behind most Solana losses.

One rule runs through all five guides: **if a check isn't written somewhere, it doesn't exist.** You learn to find where each check lives, or to prove that it's missing.

## The path

```mermaid
flowchart LR
    R["00 · Rust Fundamentals<br/>+ cargo exercises"] --> A["01 · Solana Foundations<br/>account model as code"]
    A --> B["02 · Anchor Deep-Dive<br/>what every macro generates"]
    B --> C["03 · Security Deep-Dive<br/>core programs, verification, runtime"]
    C --> D["04 · Advanced Security<br/>bug classes + incidents + capstone"]
```

Each idea has **one home**. Later guides link back instead of teaching it again. 00 is Rust and Rust-level security. 01 is the account model as code, a native program, a first Anchor port, tokens, and the proof-of-check test pattern. 02 is Anchor. 03 is runtime invariants, the core programs, read-only verification (explorers and the CLI), CPI privilege flow, reading live protocols, and Agave. 04 is the bug-class catalogue, sourced incidents, the full audit checklist, and a capstone due-diligence report.

Every guide starts with a **Prerequisites / This file covers / This file does not cover** block and ends with previous/next links, so you can always see where you are.

| # | Guide | This file covers — you'll be able to… | Suggested time |
| --- | --- | --- | --- |
| 00 | [**Rust Fundamentals for Solana Developers**](./00-rust-fundamentals.md) | Read and write the Rust Solana code relies on: ownership, lifetimes, traits, `Result` + `thiserror`, iterators, `Rc<RefCell<…>>`, Borsh. Then the Rust security lens: overflow, panics as DoS, truncating casts, rounding, decoder bugs, SBF limits, `unsafe`, supply chain, security clippy lints, property tests and fuzzing. Graded Cargo exercises, plus spot-the-red-flag drills | 1–2 weeks |
| 01 | [**Solana Foundations: Rust and Solana Concepts in Code**](./01-solana-foundations.md) | See transactions, accounts and PDAs as structs (Rust itself stays in 00); write a native vault by hand; port it to Anchor; write your first proof-of-check test in LiteSVM; practise a first read-only look at official programs | 4–6 weeks with exercises |
| 02 | [**Anchor Framework Deep-Dive**](./02-anchor-deep-dive.md) | Read an Anchor program as the code it expands into: instruction lifecycle, every account type and constraint, CPIs, zero-copy, Token-2022, IDLs, 14 Anchor-specific bug patterns. [Eight exercises](./02-anchor-deep-dive.md#exercises), from a red-flag Accounts struct to a staking pool | 2–3 weeks |
| 03 | [**Solana Security Deep-Dive: From Account Model to Agave Runtime**](./03-solana-security-deep-dive.md) | Recite the runtime's account-model invariants; know what the core programs check and what they don't; verify upgrade authority, mint/freeze/fee/hook switches and LP holders with explorers and the CLI; trace privilege flow through CPIs; read an AMM, a lending market and a perp DEX; follow a transaction through Agave. [Eight exercises](./03-solana-security-deep-dive.md#exercises) | 8–12 weeks |
| 04 | [**Advanced Solana Security and Real-World Exploits**](./04-advanced-security-and-exploits.md) | Spot 16 bug classes with a short, annotated vulnerable snippet next to the fix; read **rug anatomy** (the switches a seller keeps) as one checklist; explain Wormhole, Cashio, Crema, Nirvana, Mango, Solend, Raydium, Cypher, Slope, Loopscale, Pump.fun, DEXX, the @solana/web3.js supply chain, the ZK ElGamal program bugs and Drift (April 2026) in account-model terms (every figure sourced); run the full audit checklist; write a capstone due-diligence report | 2–4 weeks |

Already fluent in Rust? Skim 00 and do its Level 3–4 exercises. Already shipping Anchor programs? Start at 03, then 04.

## Who it's for

- **Developers moving from EVM to Solana** who want to think like an auditor
- **Bug-bounty hunters and auditors** who keep missing Solana findings because the account model doesn't feel native yet
- **Rust beginners** who want Solana as their first serious project
- **Solana developers** who want to stop shipping the bugs in guide 04

## Run the exercises

Every guide has a clearly headed **Exercises** section (eight graded items in 02 and 03, twelve in 04; 00 and 01 have a longer levelled set). Hints and answers are in collapsible blocks. **Every guide also ships a runnable Cargo workspace** in [`exercises/`](./exercises/README.md): practice functions with a deep test suite (unit, property-based, adversarial, integration), plus a **capstone** where you spot the bug and then fix it.

| Guide | In the guide | Runnable workspace | Capstone |
| --- | --- | --- | --- |
| 00 | [14. Exercises](./00-rust-fundamentals.md#exercises): fill in a real crate, spot red flags | [00-rust-fundamentals](./exercises/00-rust-fundamentals/README.md) | Points ledger: <details><summary>bug classes</summary>wrapping arithmetic, truncating cast</details> |
| 01 | [Exercises](./01-solana-foundations.md#exercises): account model, official programs, native vault, Anchor port | [01-solana-foundations](./exercises/01-solana-foundations/README.md) | Treasury: <details><summary>bug classes</summary>missing signer check, missing owner check</details> |
| 02 | [Exercises](./02-anchor-deep-dive.md#exercises): incomplete Accounts struct, staking pool | [02-anchor-deep-dive](./exercises/02-anchor-deep-dive/README.md) | Airdrop: <details><summary>bug classes</summary>non-canonical PDA bump, missing `has_one`</details> |
| 03 | [Exercises](./03-solana-security-deep-dive.md#exercises): core-program invariants, explorer checks, pool audit | [03-solana-security-deep-dive](./exercises/03-solana-security-deep-dive/README.md) | Share vault: <details><summary>bug classes</summary>arbitrary CPI, substituted token account</details> |
| 04 | [Exercises](./04-advanced-security-and-exploits.md#exercises): incident quiz, token checklist, due-diligence report | [04-advanced-security-and-exploits](./exercises/04-advanced-security-and-exploits/README.md) | Lending market: <details><summary>bug classes</summary>spot-price oracle, limit ignores existing debt</details> |
| Blind | [Blind audit](./exercises/blind-audit/README.md): find the bugs with no count, class or test name given | [blind-audit](./exercises/blind-audit/README.md) | **Blind mode**: three targets, scored from `findings.toml` by a salted-hash grader |

The capstone bug classes are **collapsed** above so a first read is not spoiled. Prefer the guided capstones first; the [blind-audit workspace](./exercises/blind-audit/README.md) withholds the count, the class and the test names on purpose.

The workspaces need only [Rust](https://rustup.rs). This repo pins **1.95.0** in [`rust-toolchain.toml`](./rust-toolchain.toml) (rustup installs it when you enter the directory; leave your global rustup default alone). No validator, wallet or network:

```bash
git clone https://github.com/KhomDev/rugproof.git
cd rugproof/exercises/01-solana-foundations   # or any 0N-* folder

cargo test -p starter            # your work: fails until you replace the todo!()s
cargo test -p starter l1_        # one level at a time
cargo test -p solutions          # reference answers: all green
cargo test -p capstone           # exploit_* tests fail until you find and fix the bugs
cargo test -p capstone-solution  # the patched capstone: all green
```

The stubs you fill in are in `starter/src/lib.rs`. The full test suite is in `starter/tests/exercises.rs` and the same tests run against `solutions/`, so a green `starter` means your answers hold up against the same attacks as the reference ones. `cargo test` from inside `starter/` or `solutions/` also works. In each capstone, every `exploit_*` test plays the attacker locally against a toy program, and CI checks that each one really fails on the flawed version.

### Windows setup

Rust 1.85+ is required because some crates.io dependencies use edition 2024. A global rustup default of 1.79 will fail to parse those manifests; the pinned `rust-toolchain.toml` is what selects 1.95.0 in this repo.

Pick one linker. You do **not** need both.

- **Visual Studio Build Tools** (the usual MSVC target): install [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload so `link.exe` is on the path. Then `cargo test` uses the default `x86_64-pc-windows-msvc` host.
- **No Visual Studio:** install [MSYS2](https://www.msys2.org/) and the UCRT64 toolchain (`pacman -S mingw-w64-ucrt-x86_64-gcc`). Add `C:\msys64\ucrt64\bin` to your **User** PATH (so `gcc` and `dlltool` are visible in a new PowerShell window), then in this clone only:

  ```powershell
  rustup toolchain install 1.95.0-x86_64-pc-windows-gnu
  rustup override set 1.95.0-x86_64-pc-windows-gnu
  ```

  The override is local to this checkout and is not committed. Open a new terminal after changing PATH.

Guides 01–04 also tell you what to install (Solana/Agave CLI, Anchor, LiteSVM) when a task needs the real toolchain. Vulnerable snippets are for detection: don't deploy them. Only run tests against programs you wrote, or against public educational repos the guide names.

## How to read the confidence tags

Guides 01–03 tag claims so you know how much to trust them:

- **[Certain]**: spec-level, or read directly in the source
- **[Likely]**: strong evidence, but may drift between versions
- **[Guessing]**: the author's inference; verify before relying on it

Solana moves fast. These guides track **Anchor 1.x** (with notes on 0.29–0.32), **Agave**, and the **p-token** Token program; the exact pins are in [`versions.toml`](./versions.toml) (single source of truth: Anchor 1.2.2, Agave 4.4.2, pinned Rust 1.95.0; the opt-in SBF track pins Rust 1.97.1), which a monthly workflow checks against the latest releases and opens one tracking issue when they drift. Always check the version your target actually uses (`Cargo.lock`, feature gates) before writing a finding.

## Contributing

Found an error, a broken example, or something out of date? Issues and PRs are welcome. See [CONTRIBUTING.md](./CONTRIBUTING.md). Corrections with a source link (docs page, source line, SIMD, post-mortem) get merged fastest.

## License

- **Guide text** (the `.md` guides and images): [MITNC-1.1](./LICENSE-CONTENT).
- **Code** (exercises, workflows and code snippets): [MITNC-1.1](./LICENSE).

Both files have the same terms: MIT + No Capture. You may use, change, share and sell the work if you keep the notices, unless Section 2 excludes you.

## Disclaimer

Rugproof is educational material. It is **not** an audit, not legal or financial advice, and no guarantee that code following it is secure. Vulnerable examples are deliberately broken: don't deploy them. Only test exploits against code you own or programs whose bug-bounty terms allow it. Incident write-ups summarize the cited public sources; where a source reports allegations (for example a regulator's complaint), the guide says so.

## Credits

Written by [KhomDev](https://khomdev.org), with AI assistance for research and drafting; every incident fact is checked against the linked source.

Built on the work of the Solana, Anza, Anchor and audit communities, especially [sealevel-attacks](https://github.com/coral-xyz/sealevel-attacks), the [Anchor docs](https://www.anchor-lang.com), the [Agave](https://github.com/anza-xyz/agave) source, and the security teams whose public post-mortems and analyses are cited in guide 04.
