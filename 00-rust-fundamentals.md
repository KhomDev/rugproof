# Rust Fundamentals for Solana Developers

> **Rugproof** · Start of the series · [Series overview](./README.md) · [01 · Solana Foundations](./01-solana-foundations.md) →

**Prerequisites:** comfort with any programming language; Rust installed with [`rustup`](https://rustup.rs) (stable). Optional: the first few chapters of [The Rust Book](https://doc.rust-lang.org/book/).

**This file covers:** the slice of Rust that Solana programs actually use — Cargo and modules, ownership, lifetimes, structs and enums, `Result`/`thiserror`, traits, iterators, `Rc`/`RefCell`, integer overflow and rounding, Borsh, tests, `unsafe`/`no_std` recognition, and the Rust-level security habits in §13. This is the home for those ideas. Later guides link here instead of teaching them again.

**This file does not cover:** the Solana account model, PDAs, tokens, Anchor, or real incidents. Those start in [01](./01-solana-foundations.md) and finish in [04](./04-advanced-security-and-exploits.md).

**Exercises:** [jump to the Exercises section](#exercises) — graded items with hints and answers in collapsible sections.

## How to use this guide

Solana programs are written in a narrow but demanding slice of Rust. You don't need all of Rust to start, but the parts you do need (borrowing, lifetimes, traits, error handling, integer behaviour and byte layouts) show up in every program and in almost every bug. This guide teaches exactly those parts, each with a small example and a note on where it appears on Solana.

Every section ends with a pointer to a graded exercise. The exercises are a real Cargo workspace in [`exercises/00-rust-fundamentals`](./exercises/00-rust-fundamentals). Fill in the `todo!()`s in [`starter/src/lib.rs`](./exercises/00-rust-fundamentals/starter/src/lib.rs), then run the full test suite until it passes:

```bash
cd exercises/00-rust-fundamentals
cargo test -p starter            # fails on the unsolved `todo!()`s
cargo test -p starter l1_        # just Level 1
cargo test -p solutions          # reference answers, all green
```

The tests are not inside `starter/src/lib.rs`. Open [`starter/tests/exercises.rs`](./exercises/00-rust-fundamentals/starter/tests/exercises.rs) to read the full suite — the `#[test]` functions are in that file. The same suite also runs against `solutions/`. You can also `cd` into `starter/` or `solutions/` and run `cargo test` there. Reference answers live in `solutions/` and in collapsible blocks below. Hints are also in collapsible blocks: try the tests first, then open a hint, then the answer.

Sections 1–11 each end with one or more **Going deeper** subsections (for example [2.1 Moves, copies and clones](#21-going-deeper-moves-copies-and-clones)). Read them when a section felt too quick, or when an exercise's error message makes no sense yet. Each one explains why the topic matters on Solana, then gives examples, common mistakes, a **Try it** prompt and the exercise it prepares you for. The examples are labelled:

- `// runnable`: paste into `src/main.rs` of a new `cargo new` project and `cargo run`. The output shown underneath is real, from Rust 1.95.
- `// does not compile (on purpose)`: shows the compiler error you'll see for a common mistake. The error text underneath is real; read it, then fix the code.
- `// runnable: panics at runtime (on purpose)`: compiles, then crashes with the message shown.
- `// snippet`: a fragment for reading, not a full program.

None of them give away an exercise answer: they use different data and different formats from the exercises.

## Learning objectives


By the end of this guide you can:

- Explain ownership, borrowing and lifetimes well enough to read `AccountInfo<'info>` without guessing
- Model program state with structs and enums, and decode instruction bytes with `match` without ever panicking
- Write errors with `Result`, `?` and `thiserror`
- Use traits and generics to write one function that works for many account types
- Use iterators, modules, crates, Cargo and tests the way real Solana repos do
- Predict integer overflow, truncating casts and rounding, and know what `unsafe` gives up
- Predict the exact Borsh bytes of a struct
- Spot the Rust-level bugs behind Solana findings (overflow, panics, truncating casts, rounding, decoder bugs, `RefCell` misuse, SBF limits, `unsafe`) and set up the tools that catch them: security clippy lints, `cargo audit`/`cargo deny`, property tests and fuzzers


> **About the code.** Blocks marked **runnable** compile as a standalone `main.rs` or as part of the exercise crate. Other blocks are **snippets** that show one idea.

## Contents

1. [Cargo, crates and modules](#1-cargo-crates-and-modules)
   - [1.1 Going deeper: modules, visibility and paths](#11-going-deeper-modules-visibility-and-paths)
   - [1.2 Reading a `Cargo.toml` like an auditor](#12-reading-a-cargotoml-like-an-auditor)
   - [1.3 Reading compiler errors](#13-reading-compiler-errors)
2. [Ownership and borrowing](#2-ownership-and-borrowing)
   - [2.1 Going deeper: moves, copies and clones](#21-going-deeper-moves-copies-and-clones)
   - [2.2 Going deeper: borrowing in practice](#22-going-deeper-borrowing-in-practice)
   - [2.3 Slices: borrowed views into bytes](#23-slices-borrowed-views-into-bytes)
3. [Lifetimes](#3-lifetimes)
   - [3.1 Going deeper: when you must write a lifetime](#31-going-deeper-when-you-must-write-a-lifetime)
4. [Structs, enums and `match`](#4-structs-enums-and-match)
   - [4.1 Going deeper: methods, exhaustiveness and patterns](#41-going-deeper-methods-exhaustiveness-and-patterns)
5. [Error handling: `Option`, `Result`, `?` and `thiserror`](#5-error-handling-option-result--and-thiserror)
   - [5.1 Going deeper: `Option`, `Result` and the `?` operator](#51-going-deeper-option-result-and-the--operator)
   - [5.2 `unwrap`, `expect` and panics](#52-unwrap-expect-and-panics)
   - [5.3 Validate first, then write](#53-validate-first-then-write)
6. [Traits and generics](#6-traits-and-generics)
   - [6.1 Going deeper: traits, bounds and conversions](#61-going-deeper-traits-bounds-and-conversions)
7. [Iterators and closures](#7-iterators-and-closures)
   - [7.1 Going deeper: `iter`, `iter_mut`, `into_iter` and closures](#71-going-deeper-iter-iter_mut-into_iter-and-closures)
   - [7.2 Collections: `Vec`, maps and sets](#72-collections-vec-maps-and-sets)
8. [Smart pointers: `Rc` and `RefCell`](#8-smart-pointers-rc-and-refcell)
   - [8.1 Going deeper: interior mutability and runtime borrow checks](#81-going-deeper-interior-mutability-and-runtime-borrow-checks)
9. [Integers: overflow, casts and rounding](#9-integers-overflow-casts-and-rounding)
   - [9.1 Going deeper: what overflow actually does](#91-going-deeper-what-overflow-actually-does)
10. [Serialization with Borsh](#10-serialization-with-borsh)
    - [10.1 Going deeper: reading Borsh bytes by hand](#101-going-deeper-reading-borsh-bytes-by-hand)
11. [Testing: unit, property and adversarial](#11-testing-unit-property-and-adversarial)
    - [11.1 Going deeper: running and writing tests](#111-going-deeper-running-and-writing-tests)
12. [`unsafe` and `no_std`: recognition only](#12-unsafe-and-no_std-recognition-only)
13. [Rust security for on-chain code](#13-rust-security-for-on-chain-code)
14. [Exercises](#14-exercises)

---

## 1. Cargo, crates and modules

A **crate** is one compilation unit: a library (`lib.rs`) or a binary (`main.rs`). A **package** is a `Cargo.toml` with one or more crates. A **workspace** groups packages that share a `Cargo.lock` and a `target/` directory. Almost every Solana repo is a workspace: `programs/*` for on-chain code, plus clients, tests and SDK crates.

```bash
cargo new --lib my_vault     # library crate
cd my_vault
cargo add borsh --features derive
cargo add thiserror
cargo build                  # debug build
cargo test                   # build and run tests
cargo clippy                 # lints (install with: rustup component add clippy)
cargo fmt                    # formatting
```

Modules split a crate into namespaces. Items are **private by default**; `pub` exports them.

```rust
// snippet: src/lib.rs
pub mod state;          // loads src/state.rs
mod processor;          // private: only this crate can use it

pub use state::Vault;   // re-export so users write `my_vault::Vault`
```

**On Solana:** an Anchor program is a crate with `crate-type = ["cdylib", "lib"]`. `cdylib` produces the `.so` file the validator loads; `lib` lets tests and other crates import its types. `Cargo.lock` tells you the exact versions in use, which is the first thing an auditor checks.

**Features** are compile-time switches. Many Solana crates hide code behind features (`no-entrypoint`, `cpi`, `idl-build`). When code "doesn't exist", check which features are on.

### 1.1 Going deeper: modules, visibility and paths

**Why it matters.** Privacy is a security tool, not just tidiness. If a struct's balance field is private, the only way to change it is through the methods you wrote, and those methods are where the checks live. Auditors read module boundaries to answer "who can call this, and from where?".

**In plain words.** `mod name { ... }` (or `mod name;` plus a file) creates a namespace. Everything inside is private to that module and its children unless marked:

| Marker | Visible to |
| --- | --- |
| *(nothing)* | the current module and its child modules |
| `pub(crate)` | the whole crate, but not other crates |
| `pub(super)` | the parent module |
| `pub` | everyone who can reach the module |

A `pub struct` with private fields can only be *built* and *changed* inside its module. Paths work like file paths: `crate::state::Vault` from the crate root, `super::helper` from the parent, `self::x` from here. `use` makes a short name.

```rust
// runnable
mod vault {
    pub struct Vault {
        pub authority: [u8; 32],
        balance: u64, // private: only code inside `mod vault` can touch it
    }

    impl Vault {
        pub fn new(authority: [u8; 32]) -> Self {
            Vault { authority, balance: 0 }
        }
        pub fn balance(&self) -> u64 {
            self.balance
        }
        // visible anywhere in this crate, but not to other crates
        pub(crate) fn credit(&mut self, amount: u64) -> Option<()> {
            self.balance = self.balance.checked_add(amount)?;
            Some(())
        }
    }

    pub mod math {
        pub fn fee(amount: u64, bps: u64) -> Option<u64> {
            Some(amount.checked_mul(bps)? / 10_000)
        }
    }
}

use vault::{math::fee, Vault};

fn main() {
    let mut v = Vault::new([7; 32]);
    v.credit(1_000).unwrap();
    println!("balance = {}", v.balance());
    println!("fee     = {:?}", fee(v.balance(), 30));
    println!("owner   = {}", v.authority[0]);
}
```

Output:

```text
balance = 1000
fee     = Some(3)
owner   = 7
```

The same struct, used from outside its module:

```rust
// does not compile (on purpose)
mod vault {
    pub struct Vault {
        pub authority: [u8; 32],
        balance: u64,
    }
    impl Vault {
        pub fn new(authority: [u8; 32]) -> Self {
            Vault { authority, balance: 0 }
        }
    }
}

fn main() {
    let v = vault::Vault::new([0; 32]);
    println!("{}", v.balance); // the field is private to `mod vault`
}
```

Compiler error (rustc 1.95):

```text
error[E0616]: field `balance` of struct `Vault` is private
  --> src/main.rs:15:22
   |
15 |     println!("{}", v.balance); // the field is private to `mod vault`
   |                      ^^^^^^^ private field
```

**Common mistakes.**

- Making every field `pub` "to get it to compile". You lose the guarantee that all writes go through checked methods.
- Forgetting that `pub` on an item inside a private module does not make it reachable: every module on the path must be visible too.
- Putting tests in a different module and wondering why private helpers are invisible. A `#[cfg(test)] mod tests` *inside* the file can see private items through `use super::*;` (§11).

**Try it.** In the runnable example, make `credit` private (remove `pub(crate)`) and compile again. Read the error: which module is allowed to call it now?

**On Solana:** Anchor's `#[program]` module is the public surface of the program: each `pub fn` inside becomes an instruction anyone can call. A helper that was meant to be internal but is `pub` inside that module is a new, unchecked instruction. Keep helpers outside the `#[program]` module.

### 1.2 Reading a `Cargo.toml` like an auditor

Before reading any program code, read its manifests. Four things to look for:

```toml
# snippet: what to check in a program's Cargo.toml
[package]
edition = "2021"

[features]
no-entrypoint = []        # code behind cfg(feature = ...) may not be in the build you think

[dependencies]
borsh = "1"               # which version? Cargo.lock has the exact one

[profile.release]
overflow-checks = true    # without this, u64 arithmetic WRAPS in release builds (§9)
```

1. **`overflow-checks`** in `[profile.release]`. If it is missing, `a + b` wraps silently in the deployed program. The workspace root's profile is the one that counts.
2. **Features.** `#[cfg(feature = "...")]` can remove whole checks from a build.
3. **Dependency versions.** `Cargo.lock` pins the exact versions; `cargo audit` checks them against the RustSec database (§13.10).
4. **`crate-type`.** `cdylib` is the on-chain `.so`; `lib` is for tests and clients.

### 1.3 Reading compiler errors

Rust's compiler errors are long because they are precise. Read them in this order: the **code** (`E0382`), the **one-line title**, the **arrow lines** (`-->` file and line), the labels under the code (`value moved here`, `borrowed here after move`), and the `help:` line, which is often the exact fix. `rustc --explain E0382` prints a full explanation with examples.

The errors you will meet most often in this guide:

| Code | Title (short) | Usual cause | Section |
| --- | --- | --- | --- |
| E0382 | use of moved value | a value was moved into a function or variable, then used again | §2.1 |
| E0502 | cannot borrow as mutable because it is also borrowed as immutable | a `&` is still alive when you take a `&mut` | §2.2 |
| E0499 | cannot borrow as mutable more than once | two `&mut` to the same value at once | §2.2 |
| E0106 | missing lifetime specifier | a returned reference could come from more than one input | §3.1 |
| E0597 | does not live long enough | a reference outlives the value it points to | §3.1 |
| E0004 | non-exhaustive patterns | a `match` misses a variant | §4.1 |
| E0277 | `?` couldn't convert the error / trait bound not satisfied | missing `From` impl, or a generic without a bound | §5.1, §6.1 |
| E0369 | binary operation cannot be applied to type `T` | a generic needs a trait bound such as `PartialOrd` | §6.1 |
| E0616 | field is private | access from outside the defining module | §1.1 |

## 2. Ownership and borrowing

Rust's central rule: **every value has exactly one owner, and you may have either many shared references (`&T`) or one mutable reference (`&mut T`) at a time, never both.** The compiler checks this before your program runs.

```rust
// runnable
fn main() {
    let name = String::from("vault");   // `name` owns the String
    let moved = name;                   // ownership moves; `name` is now unusable
    // println!("{name}");              // compile error: value moved

    let mut balance: u64 = 100;
    let r1 = &balance;                  // shared borrow
    let r2 = &balance;                  // another shared borrow: fine
    println!("{r1} {r2} {moved}");
    let m = &mut balance;               // mutable borrow: fine, r1/r2 no longer used
    *m -= 10;                           // `*` reaches through the reference
    println!("{balance}");
}
```

Small, fixed-size types (`u64`, `bool`, `[u8; 32]`) are `Copy`: assigning them copies the bits instead of moving. `String`, `Vec<T>` and most structs move unless you `.clone()` them.

**Function arguments follow the same rules.** `fn f(x: T)` takes ownership, `fn f(x: &T)` borrows read-only, `fn f(x: &mut T)` borrows mutably.

**On Solana:** your program never owns account data. The runtime owns it and lends it to you for the duration of one instruction, which is why accounts arrive as references and why you see `&mut` and `borrow_mut()` everywhere.

**Exercise 1.3** uses `&mut Account` twice in one function.

> **Later:** [01, Part A](./01-solana-foundations.md#part-a-rust-applied-to-solana-types) shows this as `AccountInfo`: the runtime owns account data and only lends it to your program.

### 2.1 Going deeper: moves, copies and clones

**Why it matters.** A Solana program handles two kinds of values: small fixed-size ones (keys, amounts, flags) and big owned ones (account data buffers, vectors of accounts). Knowing which ones move and which ones copy tells you when a value is shared, when it was duplicated, and when a function can mutate it. Accidental copies of account state are a classic bug: you change the copy, and the real account never sees the change.

**In plain words.** Assigning or passing a value does one of three things:

| What you write | For a `Copy` type (`u64`, `bool`, `[u8; 32]`, `Pubkey`) | For an owning type (`String`, `Vec<T>`, most structs) |
| --- | --- | --- |
| `let b = a;` | copies the bits; `a` still usable | **moves**; `a` is no longer usable |
| `f(a)` | copies | moves into `f`; dropped when `f` returns (unless returned) |
| `f(&a)` | borrows | borrows; `a` still owned by the caller |
| `a.clone()` | same as a copy | explicit deep copy (may allocate) |

A type can be `Copy` only if all its fields are `Copy` and it owns no heap memory. `#[derive(Clone, Copy)]` opts in.

```rust
// runnable
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pubkey([u8; 32]); // 32 bytes, no heap: can be Copy

#[derive(Debug, Clone)]
struct Account {
    owner: Pubkey,
    lamports: u64,
    data: Vec<u8>, // owns heap memory: cannot be Copy
}

fn consume(a: Account) -> usize {
    a.data.len() // `a` is dropped (freed) when this function returns
}

fn inspect(a: &Account) -> u64 {
    a.lamports // read through a shared borrow
}

fn main() {
    let k = Pubkey([1; 32]);
    let k2 = k; // Copy: `k` is still usable
    println!("same key: {}", k == k2);

    let a = Account { owner: k, lamports: 10, data: vec![0; 8] };
    println!("lamports via borrow: {}", inspect(&a));

    let b = a.clone(); // explicit, visible deep copy (allocates a new Vec)
    println!("bytes in the moved clone: {}", consume(b));
    // println!("{:?}", b); // would not compile: `b` was moved into `consume`

    println!("original still usable: {} bytes, owner byte {}", a.data.len(), a.owner.0[0]);
}
```

Output:

```text
same key: true
lamports via borrow: 10
bytes in the moved clone: 8
original still usable: 8 bytes, owner byte 1
```

And the mistake the compiler catches:

```rust
// does not compile (on purpose)
fn consume(v: Vec<u8>) -> usize {
    v.len()
}

fn main() {
    let data = vec![1u8, 2, 3];
    let n = consume(data); // ownership of the Vec moves into `consume`
    println!("{n} {}", data.len());
}
```

Compiler error (rustc 1.95):

```text
error[E0382]: borrow of moved value: `data`
 --> src/main.rs:8:24
  |
6 |     let data = vec![1u8, 2, 3];
  |         ---- move occurs because `data` has type `Vec<u8>`, which does not implement the `Copy` trait
7 |     let n = consume(data); // ownership of the Vec moves into `consume`
  |                     ---- value moved here
8 |     println!("{n} {}", data.len());
  |                        ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `consume` to borrow instead if owning the value isn't necessary
 --> src/main.rs:1:15
  |
1 | fn consume(v: Vec<u8>) -> usize {
  |    -------    ^^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     let n = consume(data.clone()); // ownership of the Vec moves into `consume`
  |                         ++++++++
```

The compiler's two suggestions are the two real fixes: borrow instead (`fn consume(v: &[u8])`), or clone if you really need a second owner.

**Common mistakes.**

- Sprinkling `.clone()` to silence E0382. It compiles, but now there are two copies of the state. If you update one, the other is stale. In on-chain code, a cloned account struct that is changed and never written back is a lost update.
- Taking `T` by value in a helper that only reads it. Take `&T` (or `&[u8]` instead of `&Vec<u8>`, `&str` instead of `&String`).

**Try it.** In `g00_move_copy`, remove `Copy` from the `derive` on `Pubkey`. Which line fails now, and why does `Account { owner: k, .. }` move `k`?

### 2.2 Going deeper: borrowing in practice

**Why it matters.** The borrow rules (many `&` or one `&mut`) are the compile-time version of a rule the Solana runtime enforces for accounts: you cannot have two live writers of the same data. Once you see them as the same rule, `RefCell` panics (§8) and duplicate-account bugs (guide 04) stop being mysterious.

**In plain words.** A borrow lasts from where it is created to its **last use**, not to the end of the block (this is called *non-lexical lifetimes*). So a shared borrow that is no longer used does not block a later mutable borrow.

```rust
// runnable
fn credit(balance: &mut u64, amount: u64) {
    *balance += amount; // `*` writes through the mutable reference
}

fn main() {
    let mut balances = vec![100u64, 50];

    let first = &balances[0];
    println!("first = {first}"); // last use of `first`: the shared borrow ends here

    credit(&mut balances[1], 25); // so a mutable borrow is allowed now

    // Two mutable views into ONE Vec: ask for disjoint halves explicitly.
    let (left, right) = balances.split_at_mut(1);
    left[0] -= 40;
    right[0] += 40;

    println!("{balances:?}");
}
```

Output:

```text
first = 100
[60, 115]
```

When a shared borrow is still used later, the compiler refuses:

```rust
// does not compile (on purpose)
fn main() {
    let mut accounts = vec![1u64, 2, 3];
    let first = &accounts[0]; // shared borrow of `accounts`
    accounts.push(4);         // needs `&mut accounts` while `first` is still alive
    println!("{first}");
}
```

Compiler error (rustc 1.95):

```text
error[E0502]: cannot borrow `accounts` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &accounts[0]; // shared borrow of `accounts`
  |                  -------- immutable borrow occurs here
4 |     accounts.push(4);         // needs `&mut accounts` while `first` is still alive
  |     ^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

That error is protecting you from a real bug: `push` may reallocate the Vec, which would leave `first` pointing at freed memory.

Two mutable borrows of the same collection:

```rust
// does not compile (on purpose)
fn main() {
    let mut balances = vec![10u64, 20];
    let from = &mut balances[0];
    let to = &mut balances[1]; // second mutable borrow of the same Vec
    *from -= 5;
    *to += 5;
    println!("{balances:?}");
}
```

Compiler error (rustc 1.95):

```text
error[E0499]: cannot borrow `balances` as mutable more than once at a time
 --> src/main.rs:4:19
  |
3 |     let from = &mut balances[0];
  |                     -------- first mutable borrow occurs here
4 |     let to = &mut balances[1]; // second mutable borrow of the same Vec
  |                   ^^^^^^^^ second mutable borrow occurs here
5 |     *from -= 5;
  |     ---------- first borrow later used here
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

The `help:` line names the fix used in the runnable example: `split_at_mut` hands out two non-overlapping `&mut` slices, so the compiler can prove they don't alias.

**Common mistakes.**

- Keeping a reference "for later" and then mutating the collection. Copy the value out first (`let first = accounts[0];` for `Copy` types), or finish reading before writing.
- Assuming two `&mut` parameters point at different things. Inside safe Rust they always do (the compiler guarantees it). Across the Solana runtime boundary they may not: the same account can be passed twice, which is why `AccountInfo` uses `RefCell`.

**Try it.** In `g00_borrow`, move the `println!("first = {first}")` line to the very end of `main`. Predict the error code before you compile.

**Exercise 1.3** (`transfer`) takes two `&mut Account`. Think about why the borrow checker is happy with that signature, and what it guarantees about `from` and `to`.

### 2.3 Slices: borrowed views into bytes

**Why it matters.** Every Solana program starts with two slices: the instruction data (`&[u8]`) and the accounts (`&[AccountInfo]`). Both come from the caller, so both can have any length. Most decoder panics in audits are a slice indexed past its end.

**In plain words.** A slice `&[T]` is a pointer plus a length into memory someone else owns: part of a `Vec`, an array, or the runtime's input buffer. `&str` is a slice of UTF-8 bytes. Slicing with a range (`&data[1..9]`) and indexing (`data[0]`) **panic** when out of bounds; the `.get(...)` versions return `Option` instead.

| Operation | Out of bounds |
| --- | --- |
| `data[i]`, `&data[a..b]` | panics |
| `data.get(i)`, `data.get(a..b)` | `None` |
| `data.split_first()`, `split_last()` | `None` on an empty slice |
| `<[u8; N]>::try_from(slice)` | `Err` unless the length is exactly `N` |
| `data.chunks(n)`, `windows(n)` | never panics (`n` must be > 0) |

```rust
// runnable
fn main() {
    // tag 2, then a little-endian u64 (1000), then one stray byte
    let data: Vec<u8> = vec![2, 0xe8, 0x03, 0, 0, 0, 0, 0, 0, 0xff];

    let all: &[u8] = &data; // a slice borrows (part of) the Vec: pointer + length
    let head = &data[..1];
    let body = &data[1..9];
    println!("len {} head {:?} body {:?}", all.len(), head, body);

    // `.get(range)` never panics: it returns None when the range is out of bounds
    println!("{:?} {:?}", data.get(1..9).map(|s| s.len()), data.get(5..20));

    // slice -> fixed-size array: fails cleanly when the length is wrong
    let arr: Result<[u8; 8], _> = body.try_into();
    println!("u64 = {:?}", arr.map(u64::from_le_bytes));
    let short: Result<[u8; 8], _> = data[1..4].try_into();
    println!("3 bytes into [u8; 8] fails: {}", short.is_err());

    if let Some((first, rest)) = data.split_first() {
        println!("first {first}, {} left", rest.len());
    }
    for chunk in data.chunks(4) {
        print!("{chunk:?} ");
    }
    println!();

    let name: &str = "vault___config"; // &str is a slice of UTF-8 bytes
    println!("{} {}", &name[..8], name.len());
}
```

Output:

```text
len 10 head [2] body [232, 3, 0, 0, 0, 0, 0, 0]
Some(8) None
u64 = Ok(1000)
3 bytes into [u8; 8] fails: true
first 2, 9 left
[2, 232, 3, 0] [0, 0, 0, 0] [0, 255] 
vault___ 14
```

What indexing past the end looks like at runtime:

```rust
// runnable: panics at runtime (on purpose)
fn main() {
    let data = vec![1u8, 2, 3];
    let i = std::hint::black_box(5); // pretend the index came from user input
    println!("{}", data[i]);
}
```

Output (exit code 101):

```text
thread 'main' panicked at src/main.rs:4:24:
index out of bounds: the len is 3 but the index is 5
```

**Common mistakes.**

- `let tag = data[0];` before checking that `data` is non-empty.
- `&data[1..9]` when the caller sent 5 bytes. Use `data.get(1..9)` and turn `None` into your own error.
- Accepting a slice that is *longer* than expected without noticing. If a format says "exactly 8 bytes", trailing bytes are a sign of a mis-built or malicious instruction, and two different byte strings now decode to the same instruction.
- Slicing a `&str` in the middle of a multi-byte character: `&"é"[..1]` panics. Slice bytes, not text, when parsing.

**Try it.** Change `data.get(5..20)` to `&data[5..20]` and run it. Then write a one-line function `fn read_u16(data: &[u8], at: usize) -> Option<u16>` that never panics, and test it with `at = usize::MAX`.

**Exercise 2.1** (`decode_instruction`) is exactly this situation: it must reject wrong lengths and never panic, and its property test feeds it random bytes.

## 3. Lifetimes

A **lifetime** names how long a borrow is valid. Most of the time the compiler infers it. You must write one when a function returns a reference derived from its inputs, or when a struct stores a reference.

```rust
// runnable
// The returned &str lives no longer than the shorter of `a` and `b`.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

// A struct that borrows: it cannot outlive the data it points to.
struct View<'a> {
    data: &'a [u8],
}

fn main() {
    let bytes = vec![1, 2, 3];
    let v = View { data: &bytes };
    println!("{} {}", longest("pool", "vault"), v.data.len());
}
```

`'static` means "valid for the whole program", e.g. string literals and constants.

**On Solana:** every `AccountInfo<'info>` borrows from the input buffer the runtime hands your program. The `'info` lifetime says "this account view lives as long as the instruction's input", and Anchor's `Context<'info, T>` threads it through. When you see a wall of `'info`, read it as "borrowed from the transaction input".

**Exercise 1.1** asks you to write `longest`.

> **Later:** the `'info` lifetime on `AccountInfo<'info>` is this idea with a name Anchor chose. It is applied as a Solana type in [01, Part A](./01-solana-foundations.md#part-a-rust-applied-to-solana-types).

### 3.1 Going deeper: when you must write a lifetime

**Why it matters.** Lifetimes are how Rust proves that a view into account data can't outlive the data. You will mostly *read* them (`AccountInfo<'info>`, and `Context<'info, T>` in Anchor 1.x or `Context<'_, '_, '_, 'info, T>` in 0.x), but writing a small parser or a struct that holds a slice of the input means writing them yourself.

**In plain words.** A lifetime parameter like `'a` is a *name for a region of the program* during which a borrow is valid. It doesn't change how long anything lives; it only lets the compiler check that the references you return or store don't outlive what they point to. Most of the time the compiler fills them in for you using three **elision rules**:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, the output gets it.
3. If one of the inputs is `&self` or `&mut self`, the output gets `self`'s lifetime.

So `fn tag(data: &[u8]) -> &[u8]` needs nothing written. With two reference inputs and a reference output, none of the rules apply, and you must say which input the result borrows from:

```rust
// does not compile (on purpose)
// Two input references: which one does the result borrow from?
fn pick(a: &str, b: &str) -> &str {
    if a.is_empty() { b } else { a }
}

fn main() {
    println!("{}", pick("", "vault"));
}
```

Compiler error (rustc 1.95):

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:30
  |
2 | fn pick(a: &str, b: &str) -> &str {
  |            ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
2 | fn pick<'a>(a: &'a str, b: &'a str) -> &'a str {
  |        ++++     ++          ++          ++
```

The help text writes the fix for you: tie both inputs and the output to one lifetime `'a`, which means "the result is valid as long as *both* inputs are". That is exactly what the guide's `longest` example above does.

A struct that stores a reference needs a lifetime parameter too. Here `Reader<'a>` walks through borrowed bytes, and `take` returns slices tied to the *buffer* (`'a`), not to the reader:

```rust
// runnable
// One reference in, one reference out: the compiler infers (elides) the lifetime.
fn tag(data: &[u8]) -> &[u8] {
    &data[..data.len().min(8)]
}

// A cursor over borrowed bytes. It cannot outlive the buffer it reads.
struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }

    // The result borrows from the original buffer ('a), not from `self`,
    // so you can keep it after taking the next piece.
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let out = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(out)
    }
}

fn main() {
    let input = b"vault___\x05\x00rest".to_vec();
    println!("{:?}", std::str::from_utf8(tag(&input)));

    let mut r = Reader::new(&input);
    let t = r.take(8);
    let n = r.take(2);
    let too_much = r.take(100);
    println!("{:?} {:?} {:?}", t.map(|b| b.len()), n, too_much);
}
```

Output:

```text
Ok("vault___")
Some(8) Some([5, 0]) None
```

And the error lifetimes exist to prevent: a reference that outlives its value.

```rust
// does not compile (on purpose)
fn main() {
    let r;
    {
        let name = String::from("vault");
        r = &name;
    } // `name` is dropped here, but `r` still points at it
    println!("{r}");
}
```

Compiler error (rustc 1.95):

```text
error[E0597]: `name` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let name = String::from("vault");
  |             ---- binding `name` declared here
5 |         r = &name;
  |             ^^^^^ borrowed value does not live long enough
6 |     } // `name` is dropped here, but `r` still points at it
  |     - `name` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

**Common mistakes.**

- Adding `'static` to make an error go away. `&'static` means "lives for the whole program" (string literals, constants). It is almost never right for data that came from an instruction.
- Returning a reference to a local variable. Return an owned value (`String`, `Vec<u8>`) or borrow from an input instead.
- Writing `fn take(&mut self, n: usize) -> Option<&[u8]>` in `Reader`. By rule 3 the result would borrow `self`, so you could not call `take` again while holding the first result. Writing `&'a [u8]` says it borrows the buffer.

**Try it.** In `Reader::take`, change the return type to `Option<&[u8]>`, then try to use `t` after the second `take`. Read the error, and explain in one sentence why `'a` fixes it.

**Exercise 1.1** (`longest`) is the smallest function that needs an explicit lifetime. Its tie-break rule is tested separately (`l1_1_longest`).

## 4. Structs, enums and `match`

Structs group named fields. Enums are "one of these variants", and each variant can carry data. `match` must handle every variant, which is what makes enums good for instruction dispatch.

```rust
// runnable
#[derive(Debug)]
enum Instruction {
    Initialize,
    Deposit { amount: u64 },
    Withdraw { amount: u64 },
}

fn describe(ix: &Instruction) -> String {
    match ix {
        Instruction::Initialize => "init".to_string(),
        Instruction::Deposit { amount } => format!("deposit {amount}"),
        Instruction::Withdraw { amount } if *amount == 0 => "no-op withdraw".to_string(),
        Instruction::Withdraw { amount } => format!("withdraw {amount}"),
    }
}

fn main() {
    println!("{}", describe(&Instruction::Deposit { amount: 5 }));
}
```

`Option<T>` (`Some(v)` / `None`) and `Result<T, E>` (`Ok(v)` / `Err(e)`) are ordinary enums. `if let` and `let … else` are shorthand for a one-arm `match`:

```rust
// snippet
let Some((&tag, rest)) = data.split_first() else {
    return Err(VaultError::InvalidInstruction);
};
```

**On Solana:** a native program's `process_instruction` receives raw `&[u8]` instruction data and must decode it. Decoding untrusted bytes is attack surface: any input that makes your decoder panic, or that two variants both accept, is a bug.

**Exercise 2.1** decodes instruction bytes and must never panic.

### 4.1 Going deeper: methods, exhaustiveness and patterns

**Why it matters.** Program state and instructions are naturally "one of several cases": an account is uninitialized, active or closed; an instruction is initialize, deposit or withdraw. Enums plus `match` make the compiler check that you handled every case, which turns a whole class of "forgot the closed state" bugs into compile errors.

**In plain words.**

- **Methods** go in `impl Type { ... }`. `&self` borrows, `&mut self` borrows mutably, `self` takes ownership (or copies, for `Copy` types). Functions without `self` (like `Vault::new`) are *associated functions*, called with `Type::name`.
- **`match` is exhaustive.** Every possible value must be covered, or it does not compile. `_` covers "everything else". Use it sparingly on your own enums: a new variant added later should cause compile errors at every `match` that needs a decision.
- **Patterns** can destructure (`State::Active { balance }`), bind a sub-slice (`[1, rest @ ..]`), and add a guard (`if rest.len() == 2`). Arms are tried top to bottom, so put specific arms before general ones.
- **`matches!(value, pattern)`** is a boolean shortcut for a one-arm `match`.

```rust
// runnable
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Uninitialized,
    Active { balance: u64 },
    Closed,
}

impl State {
    // Methods live in `impl` blocks. `self` here is taken by value (State is Copy).
    fn deposit(self, amount: u64) -> Result<State, &'static str> {
        match self {
            State::Uninitialized => Err("initialize first"),
            State::Active { balance } => balance
                .checked_add(amount)
                .map(|b| State::Active { balance: b })
                .ok_or("overflow"),
            State::Closed => Err("account is closed"),
        }
    }
}

// Slice patterns: match on the shape of the bytes, never index out of bounds.
fn kind(bytes: &[u8]) -> &'static str {
    match bytes {
        [] => "empty",
        [0] => "tag 0, no payload",
        [1, rest @ ..] if rest.len() == 2 => "tag 1 with a 2-byte payload",
        [1, ..] => "tag 1 with the wrong payload length",
        [t, ..] if *t > 1 => "unknown tag",
        _ => "tag 0 with unexpected payload",
    }
}

fn main() {
    let s = State::Active { balance: 5 };
    println!("{:?}", s.deposit(10));
    println!("{:?}", State::Closed.deposit(1));
    println!("{:?}", State::Uninitialized.deposit(1));
    println!("is active: {}", matches!(s, State::Active { .. }));
    for b in [&[][..], &[0], &[0, 0], &[1, 9, 9], &[1, 9], &[7, 1]] {
        println!("{b:?} -> {}", kind(b));
    }
}
```

Output:

```text
Ok(Active { balance: 15 })
Err("account is closed")
Err("initialize first")
is active: true
[] -> empty
[0] -> tag 0, no payload
[0, 0] -> tag 0 with unexpected payload
[1, 9, 9] -> tag 1 with a 2-byte payload
[1, 9] -> tag 1 with the wrong payload length
[7, 1] -> unknown tag
```

Forget a variant and the compiler lists exactly which one:

```rust
// does not compile (on purpose)
enum State {
    Uninitialized,
    Active { balance: u64 },
    Closed,
}

fn balance(s: &State) -> u64 {
    match s {
        State::Uninitialized => 0,
        State::Active { balance } => *balance,
        // forgot State::Closed
    }
}

fn main() {
    println!("{}", balance(&State::Active { balance: 3 }));
}
```

Compiler error (rustc 1.95):

```text
error[E0004]: non-exhaustive patterns: `&State::Closed` not covered
  --> src/main.rs:8:11
   |
 8 |     match s {
   |           ^ pattern `&State::Closed` not covered
   |
note: `State` defined here
  --> src/main.rs:1:6
   |
 1 | enum State {
   |      ^^^^^
...
 4 |     Closed,
   |     ------ not covered
   = note: the matched value is of type `&State`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         State::Active { balance } => *balance,
11 ~         &State::Closed => todo!(),
   |
```

**A state machine in types.** Notice that `deposit` on a `Closed` account cannot accidentally succeed: there is no code path that turns `Closed` into `Active`. Encoding states as enum variants (instead of a pile of booleans like `is_initialized`, `is_closed`) removes impossible combinations such as "closed but initialized".

**Common mistakes.**

- A catch-all `_ => Ok(())` arm. Unknown input should usually be an error, not a silent success.
- Matching on raw `u8` tags with no error arm, or with a panic (`_ => unreachable!()`) on attacker-controlled bytes.
- Overlapping arms in the wrong order: `[1, ..]` placed before `[1, rest @ ..] if ...` makes the second arm unreachable. The compiler warns about unreachable patterns; don't ignore the warning.

**Try it.** Add a fourth variant `Frozen` to `State` in `g00_enums` and compile. Count the places the compiler makes you decide what `Frozen` means.

**Exercise 2.1** decodes `[tag, ...payload]` into an enum. Slice patterns and `match` are one clean way to express "this tag, and exactly this many payload bytes".

## 5. Error handling: `Option`, `Result`, `?` and `thiserror`

Rust has no exceptions. Fallible functions return `Result<T, E>`, and the `?` operator returns early with the error:

```rust
// snippet
fn read_u64(data: &[u8], offset: usize) -> Result<u64, VaultError> {
    let end = offset.checked_add(8).ok_or(VaultError::InvalidInstruction)?;
    let bytes: [u8; 8] = data
        .get(offset..end)                        // None if out of range (no panic)
        .ok_or(VaultError::InvalidInstruction)?
        .try_into()
        .map_err(|_| VaultError::InvalidInstruction)?;
    Ok(u64::from_le_bytes(bytes))
}
```

`unwrap()` and `expect()` turn errors into panics. In on-chain code a panic aborts the transaction with a generic error, so prefer returning a specific error.

The [`thiserror`](https://docs.rs/thiserror) crate derives `std::error::Error` and `Display` for your error enum:

```rust
// snippet (used in the exercise crate)
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VaultError {
    #[error("insufficient funds: have {have}, need {need}")]
    InsufficientFunds { have: u64, need: u64 },
    #[error("arithmetic overflow")]
    Overflow,
    #[error("invalid instruction data")]
    InvalidInstruction,
}
```

**On Solana:** native programs convert custom errors to `ProgramError::Custom(code)`. Anchor's `#[error_code]` does the same and adds a numeric offset (6000 and up for your errors). Error *codes* are part of your public API: reordering variants changes them.

**Exercise 1.3** returns a `thiserror` error and must leave state unchanged on failure.

### 5.1 Going deeper: `Option`, `Result` and the `?` operator

**Why it matters.** On Solana every instruction either succeeds or returns an error, and any error rolls back the whole transaction. That makes error handling the main control flow of a program: each check is a line that returns an error when something is wrong. A precise error type also makes failed transactions debuggable for users and auditors.

**In plain words.**

- **`Option<T>`** means "maybe a value": `Some(v)` or `None`. Use it when absence is normal and needs no explanation (`checked_add` overflow, `get` out of range).
- **`Result<T, E>`** means "a value or an error that says why": `Ok(v)` or `Err(e)`.
- **`?`** on a `Result` returns early with the error, converting it with `From` into the function's error type. On an `Option` (in a function returning `Option`) it returns `None` early.
- **Converting between them:** `opt.ok_or(err)` / `opt.ok_or_else(|| err)` turns `Option` into `Result`; `res.ok()` drops the error; `res.map_err(|e| ...)` changes the error type; `unwrap_or(default)` supplies a fallback.

| You have | You want | Use |
| --- | --- | --- |
| `Option<T>` | `Result<T, E>` | `.ok_or(e)?` |
| `Result<T, E1>` | `Result<T, E2>` | `.map_err(\|_\| e2)?`, or `impl From<E1> for E2` and plain `?` |
| `Result<T, E>` | `Option<T>` | `.ok()` |
| either | a value, with a safe default | `.unwrap_or(x)`, `.unwrap_or_default()` |

```rust
// runnable (needs `thiserror = "2"` in `[dependencies]`)
use std::array::TryFromSliceError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ParseError {
    #[error("input too short: need {need} bytes, got {got}")]
    TooShort { need: usize, got: usize },
    #[error("unknown tag {0}")]
    UnknownTag(u8),
    #[error("payload has the wrong length")]
    BadLength(#[from] TryFromSliceError), // lets `?` convert the std error
}

// Format: [7, fee_bps as a little-endian u16]
fn parse_fee(data: &[u8]) -> Result<u16, ParseError> {
    let (&tag, rest) = data
        .split_first()
        .ok_or(ParseError::TooShort { need: 1, got: 0 })?;
    if tag != 7 {
        return Err(ParseError::UnknownTag(tag));
    }
    let bytes: [u8; 2] = rest.try_into()?; // TryFromSliceError -> ParseError::BadLength
    Ok(u16::from_le_bytes(bytes))
}

fn main() {
    println!("{:?}", parse_fee(&[7, 0x2c, 0x01]));
    for bad in [&[][..], &[3, 0, 0], &[7, 1]] {
        match parse_fee(bad) {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("error: {e}"), // Display text from #[error(...)]
        }
    }

    let maybe: Option<u64> = None;
    println!("{:?}", maybe.ok_or("missing")); // Option -> Result
    let r: Result<u64, &str> = Err("boom");
    println!("{:?} {}", r.ok(), r.unwrap_or(0)); // Result -> Option, or a default
}
```

Output:

```text
Ok(300)
error: input too short: need 1 bytes, got 0
error: unknown tag 3
error: payload has the wrong length
Err("missing")
None 0
```

`#[from]` (from `thiserror`) writes the `From` impl, so `?` can convert `TryFromSliceError` into `ParseError::BadLength` by itself. Without that impl:

```rust
// does not compile (on purpose)
#[derive(Debug)]
enum VaultError {
    InvalidInstruction,
}

fn read_amount(data: &[u8]) -> Result<u64, VaultError> {
    // try_into returns Result<_, TryFromSliceError>, and VaultError has no
    // `From<TryFromSliceError>` impl, so `?` does not know how to convert it.
    let bytes = <[u8; 8]>::try_from(data)?;
    Ok(u64::from_le_bytes(bytes))
}

fn main() {
    println!("{:?}", read_amount(&[0; 8]));
    let _ = VaultError::InvalidInstruction;
}
```

Compiler error (rustc 1.95):

```text
error[E0277]: `?` couldn't convert the error to `VaultError`
 --> src/main.rs:9:42
  |
6 | fn read_amount(data: &[u8]) -> Result<u64, VaultError> {
  |                                ----------------------- expected `VaultError` because of this
...
9 |     let bytes = <[u8; 8]>::try_from(data)?;
  |                 -------------------------^ the trait `From<TryFromSliceError>` is not implemented for `VaultError`
  |                 |
  |                 this can't be annotated with `?` because it has type `Result<_, TryFromSliceError>`
  |
note: `VaultError` needs to implement `From<TryFromSliceError>`
 --> src/main.rs:2:1
  |
2 | enum VaultError {
  | ^^^^^^^^^^^^^^^
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

### 5.2 `unwrap`, `expect` and panics

`unwrap()` and `expect("msg")` say "I promise this is `Some`/`Ok`; if not, crash". That is fine in tests and in code where the failure really is impossible (for example `borsh::to_vec` writing into a `Vec`). It is not fine on anything that depends on input:

```rust
// runnable: panics at runtime (on purpose)
fn main() {
    let stored: Option<u64> = std::hint::black_box(None);
    let balance = stored.expect("vault balance must be initialized");
    println!("{balance}");
}
```

Output (exit code 101):

```text
thread 'main' panicked at src/main.rs:3:26:
vault balance must be initialized
```

On-chain, a panic aborts the transaction. The message appears in the program logs, but the client gets a generic "program failed to complete" error instead of a custom error code it can match on. In off-chain services (keepers, indexers, bots) a panic can stop the whole process. Prefer returning a named error.

### 5.3 Validate first, then write

A function that changes state should leave it **unchanged** when it returns an error. The simplest way is to do every check first and every write last:

```rust
// runnable
#[derive(Debug, Clone, PartialEq)]
struct Config {
    fee_bps: u16,
    max_deposit: u64,
}

const MAX_FEE_BPS: u16 = 1_000;

// BAD: writes the first field, then fails on the second.
fn update_bad(c: &mut Config, fee_bps: u16, max_deposit: u64) -> Result<(), &'static str> {
    c.fee_bps = fee_bps;
    if max_deposit == 0 {
        return Err("max_deposit must be > 0");
    }
    c.max_deposit = max_deposit;
    Ok(())
}

// GOOD: check everything first, then write.
fn update_good(c: &mut Config, fee_bps: u16, max_deposit: u64) -> Result<(), &'static str> {
    if fee_bps > MAX_FEE_BPS {
        return Err("fee too high");
    }
    if max_deposit == 0 {
        return Err("max_deposit must be > 0");
    }
    c.fee_bps = fee_bps;
    c.max_deposit = max_deposit;
    Ok(())
}

fn main() {
    let mut a = Config { fee_bps: 30, max_deposit: 100 };
    let mut b = a.clone();
    println!("bad:  {:?} -> {:?}", update_bad(&mut a, 500, 0), a);
    println!("good: {:?} -> {:?}", update_good(&mut b, 500, 0), b);
}
```

Output:

```text
bad:  Err("max_deposit must be > 0") -> Config { fee_bps: 500, max_deposit: 100 }
good: Err("max_deposit must be > 0") -> Config { fee_bps: 30, max_deposit: 100 }
```

`update_bad` returned an error but still changed `fee_bps`. On-chain, a returned error rolls back the transaction, which hides this bug at the top level. But the same helper may be called from tests, from off-chain code, or from another function that catches the error and carries on, and then the half-written state is real. The exercise tests check this property directly.

**Common mistakes.**

- One generic error (`InvalidInput`) for every failure. Tests and users can't tell "not enough funds" from "bad bytes". Give each failure its own variant, with data when useful (`InsufficientFunds { have, need }`).
- Reordering or deleting variants of a public error enum. Anchor's `#[error_code]` numbers variants in order from 6000, so clients that match on codes break.
- `?` inside a loop that has already written some state. Check the whole batch, then apply it.

**Try it.** In `g00_errors`, add a variant `TrailingBytes` and make `parse_fee(&[7, 1, 2, 3])` return it instead of `BadLength`. You will need to check the length before `try_into`.

**Exercise 1.3** (`transfer`) needs two different error variants and must not change either account on failure. The test `prop_transfer_conserves` checks that no lamports are created or destroyed, whatever happens.

## 6. Traits and generics

A **trait** is a set of methods (and constants) a type promises to provide. **Generics** let one function work for any type that keeps the promise. Trait **bounds** (`T: Trait`) state the promise.

```rust
// runnable
trait Discriminator {
    const DISCRIMINATOR: [u8; 8];
}

struct Vault;
impl Discriminator for Vault {
    const DISCRIMINATOR: [u8; 8] = *b"vault___";
}

// Works for any T that has a discriminator.
fn has_tag<T: Discriminator>(data: &[u8]) -> bool {
    data.len() >= 8 && data[..8] == T::DISCRIMINATOR
}

fn main() {
    println!("{}", has_tag::<Vault>(b"vault___rest"));
}
```

Traits you'll meet constantly: `Clone`, `Copy`, `Debug`, `PartialEq`, `Default`, `From`/`Into`, `TryFrom`, `AsRef`, and serialization traits like `BorshSerialize`/`BorshDeserialize`. `#[derive(...)]` generates implementations for you.

**On Solana:** Anchor is built from traits. `Accounts`, `AccountSerialize`, `AccountDeserialize`, `Owner` and `Discriminator` are all traits, and `Account<'info, T>` only accepts a `T` that implements them. That is how Anchor checks the owner and the 8-byte discriminator for you. Programs that hand-roll loading often forget the discriminator check, which leads to *type cosplay* (one account type passed where another was expected), covered in guide 04.

**Exercise 3.1** builds a generic `load::<T>()` that rejects the wrong account type.

### 6.1 Going deeper: traits, bounds and conversions

**Why it matters.** Anchor is a trait library. `Account<'info, T>` only accepts a `T` that implements `AccountSerialize`, `AccountDeserialize` and `Owner` (all generated by `#[account]`, which also implements `Discriminator`), and that is how it can check the owner and the 8-byte type tag for you. Writing your own small traits shows you what those bounds guarantee, and what is *missing* when hand-written code skips them.

**In plain words.**

- A trait lists **methods** (with or without a default body), **associated constants** and **associated types**. `impl Trait for Type` fills them in.
- A **bound** `T: Trait` (or `where T: Trait`) lets a generic function use the trait's methods on `T`. Without the bound, the compiler knows nothing about `T`.
- Generics are **monomorphised**: `print_all::<Lamports>` and `print_all::<Config>` become two separate compiled functions. This is called static dispatch. `&dyn Trait` is the alternative (dynamic dispatch through a vtable), useful for mixed lists but rarely needed on-chain.
- `From`/`Into` are infallible conversions; `TryFrom`/`TryInto` can fail. Implement `TryFrom<u8>` for an enum and you get a safe "byte to variant" decoder.
- `#[derive(...)]` writes standard impls: `Debug` (printing), `Clone`/`Copy`, `PartialEq`/`Eq` (`==`), `PartialOrd`/`Ord` (`<`, `max`, sorting), `Default`, `Hash`.

```rust
// runnable
trait Describe {
    const NAME: &'static str; // associated constant: every implementor must set it

    // default method: implementors get it for free, and may override it
    fn summary(&self) -> String {
        format!("<{}>", Self::NAME)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Lamports(u64);

impl Describe for Lamports {
    const NAME: &'static str = "lamports";
    fn summary(&self) -> String {
        format!("{} lamports", self.0)
    }
}

struct Config;
impl Describe for Config {
    const NAME: &'static str = "config"; // keeps the default `summary`
}

// One generic function, compiled once per concrete T (static dispatch).
fn print_all<T>(items: &[T])
where
    T: Describe,
{
    for i in items {
        println!("{}", i.summary());
    }
}

#[derive(Debug, PartialEq)]
enum Side {
    Bid,
    Ask,
}

// TryFrom: a conversion that can fail. Perfect for "byte -> enum".
impl TryFrom<u8> for Side {
    type Error = String;
    fn try_from(b: u8) -> Result<Self, Self::Error> {
        match b {
            0 => Ok(Side::Bid),
            1 => Ok(Side::Ask),
            other => Err(format!("bad side {other}")),
        }
    }
}

// From: a conversion that cannot fail. You get `.into()` for free.
impl From<u64> for Lamports {
    fn from(v: u64) -> Self {
        Lamports(v)
    }
}

fn main() {
    print_all(&[Lamports(5), Lamports(7)]);
    print_all(&[Config]);
    println!("{:?} {:?}", Side::try_from(1), Side::try_from(9));
    let l: Lamports = 42.into();
    println!("{l:?} default={:?} max={:?}", Lamports::default(), Lamports(3).max(Lamports(9)));
}
```

Output:

```text
5 lamports
7 lamports
<config>
Ok(Ask) Err("bad side 9")
Lamports(42) default=Lamports(0) max=Lamports(9)
```

A generic function with no bound:

```rust
// does not compile (on purpose)
// Without a bound, the compiler cannot assume T supports `>`.
fn larger<T>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", larger(3u64, 9));
}
```

Compiler error (rustc 1.95):

```text
error[E0369]: binary operation `>` cannot be applied to type `T`
 --> src/main.rs:3:10
  |
3 |     if a > b { a } else { b }
  |        - ^ - T
  |        |
  |        T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
2 | fn larger<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
  |            ++++++++++++++++++++++
```

**The newtype pattern.** `struct Lamports(u64)` above is a *newtype*: a one-field wrapper that costs nothing at runtime but stops you from mixing up a lamport amount with a token amount or a timestamp. Mixing units is a real source of findings (for example decimals confusion between two tokens). Newtypes make it a compile error.

**Common mistakes.**

- Implementing a trait with a constant that collides with another type's (two account types with the same 8-byte discriminator). The compiler can't catch that; a test can.
- Using `as` for conversions between your own types. Write `From`/`TryFrom` so the conversion rules live in one place.
- Over-generic code. A function that is generic over five traits is hard to audit. Use generics where several real types need the same logic, as in **exercise 3.1**.

**Try it.** Give `Config` its own `summary` that prints `"config (no data)"`. Then add a bound to `larger` in the failing example so it compiles, and call it with two `Lamports` values. Which derive does `Lamports` need?

**Exercise 3.1** (`store` and `load`) is a generic function over `T: Discriminator + BorshSerialize` (and `BorshDeserialize` for `load`). The bounds are given; your job is to use what they promise.

## 7. Iterators and closures

Iterators are lazy pipelines over a collection. Closures (`|x| x + 1`) are inline functions that can capture variables.

```rust
// runnable
fn main() {
    let balances = [5u64, 0, 9, 5, 1];
    let total: u64 = balances.iter().sum();
    let non_zero = balances.iter().filter(|b| **b > 0).count();
    let doubled: Vec<u64> = balances.iter().map(|b| b * 2).collect();
    // Checked sum: stops at the first overflow and returns None.
    let safe_total = balances.iter().try_fold(0u64, |acc, b| acc.checked_add(*b));
    println!("{total} {non_zero} {doubled:?} {safe_total:?}");
}
```

Know these: `iter`, `iter_mut`, `into_iter`, `map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `fold`, `try_fold`, `any`, `all`, `find`, `collect`.

**On Solana:** `remaining_accounts` and account lists are iterated constantly. Watch for loops that are unbounded in user-controlled data (compute exhaustion) and for `sum()` on `u64` with overflow checks off (silent wrap in release builds unless `overflow-checks = true`).

**Exercises 1.2 and 2.2** use `try_fold`, `filter` and `sort_by_key`.

### 7.1 Going deeper: `iter`, `iter_mut`, `into_iter` and closures

**Why it matters.** Iterator chains are how real programs total balances, check every account in a list, and pick the top entries. They are also where silent overflow (`sum()`), unbounded loops over user-supplied lists, and order-dependent bugs hide.

**In plain words.**

| Method | Yields | Collection afterwards |
| --- | --- | --- |
| `v.iter()` | `&T` | still yours |
| `v.iter_mut()` | `&mut T` | still yours, possibly changed |
| `v.into_iter()` | `T` (owned) | gone (moved) |

Adapters (`map`, `filter`, `zip`, `enumerate`, `take`, `skip`) build a lazy pipeline. Nothing runs until a **consumer** pulls items: `collect`, `sum`, `count`, `fold`, `try_fold`, `any`, `all`, `find`, `position`, or a `for` loop.

A **closure** `|x| expr` is an anonymous function that can use variables from the surrounding scope. It captures them by reference, by mutable reference, or (with `move`) by value, whichever its body needs.

```rust
// runnable
fn main() {
    let mut balances = vec![5u64, 0, 9, 5, 1];
    for b in balances.iter_mut() {
        *b += 1; // iter_mut: change elements in place
    }
    println!("{balances:?}");

    let names = vec!["alice", "bob", "carol", "dave", "erin"];
    let pairs: Vec<(usize, &str)> = names.iter().copied().enumerate().take(2).collect();
    println!("{pairs:?}");

    let min_balance = 3; // captured by the closure below
    let rich: Vec<&str> = names
        .iter()
        .zip(&balances)
        .filter(|(_, b)| **b >= min_balance)
        .map(|(n, _)| *n)
        .collect();
    println!("{rich:?}");

    println!(
        "contains 1: {}, all < 100: {}, first > 6 at {:?}",
        balances.contains(&1),
        balances.iter().all(|b| *b < 100),
        balances.iter().position(|b| *b > 6)
    );

    // Collecting into Result stops at the first error.
    let parsed: Result<Vec<u8>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<u8>()).collect();
    println!("{parsed:?}");

    // Iterators are lazy: the closure only runs for items that are pulled.
    let mut calls = 0;
    let first_two: Vec<u64> = balances
        .iter()
        .map(|b| {
            calls += 1;
            b * 2
        })
        .take(2)
        .collect();
    println!("{first_two:?} after {calls} calls");

    // `sort_by_key` is stable: equal keys keep their original order.
    let mut words = vec!["ccc", "a", "bb", "x", "yy"];
    words.sort_by_key(|w| w.len());
    println!("{words:?}");

    let owned: Vec<String> = names.into_iter().map(String::from).collect(); // consumes `names`
    println!("{}", owned.len());
}
```

Output:

```text
[6, 1, 10, 6, 2]
[(0, "alice"), (1, "bob")]
["alice", "carol", "dave"]
contains 1: true, all < 100: true, first > 6 at Some(2)
Err(ParseIntError { kind: InvalidDigit })
[12, 2] after 2 calls
["a", "x", "bb", "yy", "ccc"]
5
```

Because adapters are lazy, a pipeline with no consumer does nothing, and the compiler warns:

```rust
// runnable: compiles, with a warning
fn main() {
    let balances = vec![1u64, 2, 3];
    balances.iter().map(|b| b * 2); // builds an iterator and throws it away
    println!("{balances:?}");
}
```

Compiler warning:

```text
warning: unused `Map` that must be used
 --> src/main.rs:3:5
  |
3 |     balances.iter().map(|b| b * 2); // builds an iterator and throws it away
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: iterators are lazy and do nothing unless consumed
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
3 |     let _ = balances.iter().map(|b| b * 2); // builds an iterator and throws it away
  |     +++++++
```

Output:

```text
[1, 2, 3]
```

**Collecting into `Result`.** `iter.map(f).collect::<Result<Vec<_>, _>>()` stops at the first `Err` and returns it. It is the iterator version of `?` and is handy for "parse every account or fail".

**Sorting.** `sort` and `sort_by_key` are **stable**: elements with equal keys keep their original order (`"a"` stays before `"x"` above). `sort_unstable*` is faster but may reorder equal elements. When a test says "ties keep input order", that difference matters. For descending order, wrap the key in `std::cmp::Reverse` or sort and then think carefully about what `reverse()` does to ties.

**Common mistakes.**

- `iter().sum::<u64>()` on amounts. With `overflow-checks = false` it wraps silently. Use `try_fold` with `checked_add` (shown in §7 above), or sum into a `u128`.
- Looping over a user-supplied list with no length limit. Each iteration costs compute units; an attacker can make the instruction too expensive to ever succeed.
- Using `.unwrap()` inside a `map` closure. One bad element panics the whole call.

**Try it.** Change `sort_by_key` to `sort_unstable_by_key` in `g00_iter` and run it with a longer word list that has many equal lengths. Does the order of equal-length words still match the input? Then sort `words` by length and, within one length, alphabetically (hint: a tuple key).

**Exercises 1.2** (`total_lamports`) and **2.2** (`top_holders`) use these tools. Read each test's assertion messages, such as `"zero balances are skipped"`: they are the rules.

### 7.2 Collections: `Vec`, maps and sets

**Why it matters.** Most program state is a fixed layout, but off-chain code, tests and some on-chain logic need lists, lookups and "have I seen this before?" checks. Picking the right collection also decides whether iteration order is deterministic, which matters for anything that must give the same result on every validator.

| Type | Use it for | Iteration order |
| --- | --- | --- |
| `Vec<T>` | ordered list, push/pop at the end | insertion order |
| `BTreeMap<K, V>` | key to value, sorted keys | sorted by key, deterministic |
| `HashMap<K, V>` | key to value, fast lookups | **unspecified**, can differ between runs |
| `BTreeSet<T>` / `HashSet<T>` | "is it present?", duplicate detection | sorted / unspecified |

```rust
// runnable
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

fn main() {
    let mut v: Vec<u64> = Vec::with_capacity(4); // reserve once, push without reallocating
    v.extend([3, 1, 3, 2]);
    v.retain(|x| *x != 2); // keep only what matches
    println!("{v:?} len={}", v.len());
    let mut sorted = v.clone();
    sorted.sort();
    sorted.dedup(); // removes *consecutive* duplicates, so sort first
    println!("{sorted:?}");

    // BTreeMap: sorted by key, so iteration order is deterministic.
    let mut balances: BTreeMap<&str, u64> = BTreeMap::new();
    *balances.entry("bob").or_insert(0) += 5;
    *balances.entry("alice").or_insert(0) += 7;
    *balances.entry("bob").or_insert(0) += 1;
    println!("{balances:?}");
    println!("{:?} {:?}", balances.get("alice"), balances.get("mallory"));

    // Sets answer "is anything repeated?" in one line.
    let keys = ["a", "b", "a"];
    let unique: HashSet<&&str> = keys.iter().collect();
    println!("duplicates present: {}", unique.len() != keys.len());
    let ordered: BTreeSet<&&str> = keys.iter().collect();
    println!("{ordered:?}");

    let mut h: HashMap<u8, &str> = HashMap::new();
    h.insert(1, "one");
    println!("{:?} {:?}", h.get(&1), h.get(&2));
}
```

Output:

```text
[3, 1, 3] len=3
[1, 3]
{"alice": 7, "bob": 6}
Some(7) None
duplicates present: true
{"a", "b"}
Some("one") None
```

The `entry` API (`*map.entry(k).or_insert(0) += x`) updates a value in one lookup without a separate "does it exist?" check.

**On Solana:** on-chain code avoids large heap collections: the default heap is 32 KiB and every operation costs compute units. When order affects the result (for example "pay the first N users"), use `BTreeMap` or a sorted `Vec`, never `HashMap` iteration order. Duplicate detection with a set is one clean way to reject "the same account twice" (`check_distinct`, exercise 1.2 in [`exercises/03-solana-security-deep-dive`](./exercises/03-solana-security-deep-dive/README.md)).

**Common mistakes.**

- `dedup()` on an unsorted `Vec`. It only removes *consecutive* duplicates.
- Iterating a `HashMap` to build bytes that are hashed or compared. The order is not stable.
- Growing a `Vec` from user-controlled counts without a cap.

**Try it.** Write `fn has_duplicates(keys: &[[u8; 32]]) -> bool` with a `HashSet`, then again with `sort` + `windows(2)` on a copy. Which one allocates less?

## 8. Smart pointers: `Rc` and `RefCell`

`Rc<T>` lets several owners share one value (single-threaded, reference counted). `RefCell<T>` allows mutation through a shared reference, moving the borrow check **from compile time to runtime**: `borrow()` and `borrow_mut()` panic if the rules are broken, and `try_borrow_mut()` returns an error instead.

```rust
// runnable
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let lamports = Rc::new(RefCell::new(100u64));
    let alias = Rc::clone(&lamports);            // second owner of the same cell

    *alias.borrow_mut() -= 30;
    println!("{}", lamports.borrow());           // 70

    let _held = lamports.borrow_mut();
    assert!(alias.try_borrow_mut().is_err());    // second mutable borrow: error, not UB
}
```

**On Solana:** `AccountInfo` stores `lamports: Rc<RefCell<&mut u64>>` and `data: Rc<RefCell<&mut [u8]>>`. The reason: a transaction can pass **the same account twice** in one instruction, and both `AccountInfo`s must point at the same bytes. `RefCell` is what stops two live mutable views of one account. Logic that assumes two accounts are distinct, without checking, is the *duplicate mutable accounts* bug (guide 04).

**Exercise 3.3** moves lamports between two `RefCell`s and must handle "both are the same cell".

> **Later:** this is why `AccountInfo` wraps lamports and data in `Rc<RefCell<…>>`, and why a duplicate mutable account can panic at runtime. Pattern and fix: [04 §1.9](./04-advanced-security-and-exploits.md#19-duplicate-mutable-accounts).

### 8.1 Going deeper: interior mutability and runtime borrow checks

**Why it matters.** The Solana runtime may hand your program the **same account twice** in one instruction. Both `AccountInfo`s point at the same lamports and data, so the compile-time rule "one `&mut` at a time" can't be checked by the compiler. `RefCell` moves the check to runtime: it counts borrows and refuses (or panics on) a second mutable one. Understanding this is the difference between "my program panicked with `already borrowed`" being a mystery and being a duplicate-account finding.

**In plain words.**

| Type | Lets you mutate through `&` | Check | Failure |
| --- | --- | --- | --- |
| `Cell<T>` (`T: Copy`) | `get` / `set` whole values | none needed: no references handed out | can't fail |
| `RefCell<T>` | `borrow()` / `borrow_mut()` give guards | runtime borrow counter | `borrow_mut` **panics** if any borrow is alive |
| `RefCell<T>` | `try_borrow()` / `try_borrow_mut()` | same counter | returns `Err` instead of panicking |
| `Rc<T>` | (sharing, not mutation) | reference count | — |

A **guard** (`Ref`/`RefMut`) is a value that holds the borrow. The borrow ends when the guard is dropped: at the end of the statement for a temporary, or at the end of the block for a named guard.

```rust
// runnable
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn main() {
    // Cell: get/set a Copy value through a shared reference. No borrows at all.
    let counter = Cell::new(0u32);
    counter.set(counter.get() + 1);
    println!("cell = {}", counter.get());

    // Rc<RefCell<T>>: several owners, one value, borrow rules checked at runtime.
    let data = Rc::new(RefCell::new(vec![0u8; 4]));
    let view_a = Rc::clone(&data);
    let view_b = Rc::clone(&data);
    println!("owners = {}", Rc::strong_count(&data));

    view_a.borrow_mut()[0] = 9; // the RefMut guard is dropped at the end of this statement
    println!("seen through b: {:?}", view_b.borrow());

    {
        let r1 = view_a.borrow();
        let r2 = view_b.borrow(); // many readers at once: fine
        println!("{} {}", r1[0], r2[0]);
        println!("write while reading: {:?}", view_a.try_borrow_mut().map(|_| ()));
    } // r1 and r2 are dropped here
    println!("write after the scope: {:?}", view_a.try_borrow_mut().map(|_| ()));
}
```

Output:

```text
cell = 1
owners = 3
seen through b: [9, 0, 0, 0]
9 9
write while reading: Err(BorrowMutError)
write after the scope: Ok(())
```

Two live mutable borrows of one cell (the duplicate-account situation):

```rust
// runnable: panics at runtime (on purpose)
use std::cell::RefCell;

fn main() {
    let lamports = RefCell::new(100u64);
    let from = &lamports;
    let to = &lamports; // the "same account passed twice" situation
    let mut debit = from.borrow_mut();
    let mut credit = to.borrow_mut(); // second live mutable borrow: panics
    *debit -= 10;
    *credit += 10;
}
```

Output (exit code 101):

```text
thread 'main' panicked at src/main.rs:8:25:
RefCell already borrowed
```

**Keeping guards short.** Most `RefCell` panics come from a guard that lives longer than intended. Two habits avoid them:

1. Read or write in one statement: `*acc.lamports.borrow_mut() -= x;`. The guard is dropped at the `;`.
2. If you need a named guard, put it in its own `{ ... }` block or call `drop(guard)` before the next borrow.

**Common mistakes.**

- Holding `let data = account.data.borrow_mut();` and then calling a helper that also borrows the same account. Panics only when both point at the same account, which normal tests rarely do.
- Assuming that "it never panicked in tests" means it can't. Add an adversarial test that passes the same account twice.
- Using `borrow_mut` where `try_borrow_mut` plus a proper error would make the failure clear.

**Try it.** In `g00_panic_refcell`, replace the two `borrow_mut()` calls with `try_borrow_mut()` and print the results instead of panicking. Then think about which check, done *before* borrowing, would let you return a clean error (Rust can tell whether two references point at the same place).

**Exercise 3.3** (`move_lamports`) gets two `&RefCell<u64>` that may be the same cell, or may already be borrowed by someone else. Both cases must be errors, not panics, and the test checks each one.

## 9. Integers: overflow, casts and rounding

- **Overflow.** In debug builds, `u64::MAX + 1` panics. In release builds it **wraps** to 0 unless the profile sets `overflow-checks = true`. Solana and Anchor templates set it, but check every `Cargo.toml` you audit.
- **Checked / saturating / wrapping.** `checked_add` returns `Option`; `saturating_sub` clamps at 0; `wrapping_mul` wraps on purpose. On-chain math should almost always use `checked_*`.
- **Casts.** `as` never fails: `300u16 as u8 == 44`, `-1i64 as u64 == u64::MAX`, `u128 as u64` keeps the low 64 bits. Use `u64::try_from(x)` when a value might not fit.
- **Division rounds toward zero.** Decide who the rounding should favour. In vaults and lending, round **against the user** (shares minted down, assets paid out down, debt rounded up), or attackers can extract value by repeating tiny operations.
- **Multiply before divide, in a wider type.** `amount * total_shares / total_assets` can overflow `u64`; do it in `u128`, then convert back with `try_from`.

```rust
// runnable
fn main() {
    let x: u128 = (u64::MAX as u128) + 5;
    println!("{}", x as u64);                // 4: silently truncated
    println!("{:?}", u64::try_from(x));      // Err(..): explicit failure
    println!("{:?}", 10u64.checked_sub(11)); // None
    println!("{}", 7u64 / 2);                // 3: rounds down
}
```

**Exercise 3.2** implements share math in `u128` and proves, with a property test, that a deposit followed by a withdrawal never returns more than went in.

> **Later:** token amounts are `u64`; do the multiply in `u128` and convert back with `try_from`. Findings of this shape: [04 §1.10](./04-advanced-security-and-exploits.md#110-integer-overflow-casts-and-rounding).

### 9.1 Going deeper: what overflow actually does

**Why it matters.** Most real money-losing Rust bugs on Solana are arithmetic: a wrap that turns a tiny balance into a huge one, a cast that drops high bits, or rounding that leaks a unit per operation. The behaviour depends on the build profile, so code that panics safely in your tests can wrap silently in production.

**In plain words.** The same line, two profiles. With default settings, `cargo run` (debug) has overflow checks on, and `cargo run --release` has them off:

```rust
// runnable: try it in both profiles
fn main() {
    let points: u8 = std::hint::black_box(255);
    let next = points + 1;
    println!("next = {next}");
}
```

`cargo run` (debug profile, overflow checks on):

```text
thread 'main' panicked at src/main.rs:3:16:
attempt to add with overflow
```

`cargo run --release` (release profile, default `overflow-checks = false`):

```text
next = 0
```

That is why audits check `overflow-checks = true` in `[profile.release]`, and why safe code uses the explicit methods, which behave the same in every profile:

| Method | On overflow | Use for |
| --- | --- | --- |
| `checked_add` / `_sub` / `_mul` / `_div` | returns `None` | balances, amounts, anything financial |
| `saturating_*` | clamps to `MIN`/`MAX` | counters and UI values where clamping is safe; **not** for balances |
| `wrapping_*` | wraps on purpose | hashes, sequence numbers; almost never money |
| `overflowing_*` | returns `(value, did_overflow)` | low-level code that needs both |

```rust
// runnable
fn main() {
    println!("u8 {}..={}  u64::MAX {}  i64::MIN {}", u8::MIN, u8::MAX, u64::MAX, i64::MIN);

    let a: u64 = u64::MAX - 1;
    println!("checked     {:?} {:?}", a.checked_add(1), a.checked_add(2));
    println!("saturating  {}", a.saturating_add(10));
    println!("wrapping    {}", a.wrapping_add(10));
    println!("overflowing {:?}", a.overflowing_add(10));
    println!("checked_sub {:?}  checked_div by 0 {:?}", 5u64.checked_sub(6), 5u64.checked_div(0));

    // `as` never fails, and never tells you it changed the value
    println!("300u16 as u8  = {}", 300u16 as u8);
    println!("-1i64 as u64  = {}", -1i64 as u64);
    println!("2.9f64 as u64 = {}, -5.0f64 as u64 = {}", 2.9f64 as u64, -5.0f64 as u64);
    println!("u8::try_from(300u16) = {:?}", u8::try_from(300u16));

    // integer division rounds toward zero; div_ceil rounds up
    println!("7 / 2 = {}, 7.div_ceil(2) = {}", 7u64 / 2, 7u64.div_ceil(2));

    // order matters: dividing first throws precision away
    let (amount, bps) = (999u64, 30u64);
    println!("divide first: {}, multiply first: {}", amount / 10_000 * bps, amount * bps / 10_000);

    // widen to u128 for the intermediate product, then narrow with a check
    let big = u64::MAX / 2;
    println!("u64 product: {:?}", big.checked_mul(3));
    let wide = (big as u128) * 3 / 4;
    println!("u128 path:   {:?}", u64::try_from(wide));
}
```

Output:

```text
u8 0..=255  u64::MAX 18446744073709551615  i64::MIN -9223372036854775808
checked     Some(18446744073709551615) None
saturating  18446744073709551615
wrapping    8
overflowing (8, true)
checked_sub None  checked_div by 0 None
300u16 as u8  = 44
-1i64 as u64  = 18446744073709551615
2.9f64 as u64 = 2, -5.0f64 as u64 = 0
u8::try_from(300u16) = Err(TryFromIntError(()))
7 / 2 = 3, 7.div_ceil(2) = 4
divide first: 0, multiply first: 2
u64 product: None
u128 path:   Ok(6917529027641081855)
```

**Reading the output:**

- `saturating_add` returned `u64::MAX`. For a balance, that silently destroys the excess. That's why it is not a substitute for `checked_add`.
- `-5.0f64 as u64` is `0` and `2.9f64 as u64` is `2`: float-to-int `as` truncates and clamps. Avoid floats in program math; use integers with a fixed scale (basis points, `10^decimals`).
- *Divide first* gave a fee of `0` on 999 units. Multiply first, in a type wide enough for the product, then divide once.
- `u64::try_from(u128)` is the honest way back down. `as u64` would keep only the low 64 bits.

**Rounding direction is a security decision.** Integer division rounds toward zero, which for unsigned values means **down**. `div_ceil` rounds up. The rule from the list above: round against the user, in the protocol's favour. Shares minted and assets *paid out* to a user round down; fees and debt *charged* to a user round up. If you round the wrong way, an attacker can repeat tiny operations and collect the difference every time.

**Common mistakes.**

- `(a * b) / c` in `u64` when `a * b` can exceed `u64::MAX`. Do it in `u128`.
- Mixing `checked_*` and plain operators in one expression. The plain one can still wrap.
- `as u64` on a value that came from `u128` math or from a signed type.
- Testing only with small numbers. Use `u64::MAX`, `u64::MAX - 1`, `0` and `1` in tests (and property tests for everything in between).

**Try it.** Compute 0.3% of `u64::MAX` three ways: in `u64` with `checked_mul`, in `u128` and converted back with `try_from`, and with `as`. Which ones are correct?

**Exercises 1.2** (`total_lamports`) and **3.2** (`deposit_shares`, `withdraw_assets`) depend on this section. The property test `prop_no_free_money` will find a wrong rounding direction even when every example test passes.

## 10. Serialization with Borsh

[Borsh](https://borsh.io) (Binary Object Representation Serializer for Hashing) is the default serialization format for Solana programs and Anchor accounts. It is deterministic and has no field names or type tags:

| Type | Encoding |
| --- | --- |
| `u8`, `u16`, `u32`, `u64`, `u128` (and signed) | Little-endian, fixed size |
| `bool` | 1 byte, `0` or `1` |
| `[u8; N]` / `Pubkey` | `N` raw bytes (32 for a pubkey) |
| `Option<T>` | 1 byte tag (`0` = None, `1` = Some), then `T` if present |
| `Vec<T>`, `String` | `u32` little-endian length, then the elements |
| enum | 1 byte variant index, then the variant's fields |
| struct | Fields in declaration order, no padding |

```rust
// runnable with: cargo add borsh --features derive
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug)]
struct Example { a: u8, b: u64, c: Vec<u16> }

fn main() {
    let e = Example { a: 1, b: 2, c: vec![3, 4] };
    let bytes = borsh::to_vec(&e).unwrap();
    // 1 (a) + 8 (b) + 4 (len) + 2*2 (c) = 17
    println!("{} {:?}", bytes.len(), bytes);
    let back = Example::try_from_slice(&bytes).unwrap();
    println!("{back:?}");
}
```

Two consequences matter for security:

1. **Any bytes of the right shape decode as any struct of that shape.** Borsh can't tell a `Vault { authority, balance }` from a `Config { admin, fee_bps }`. That is why Anchor prefixes every account with an 8-byte discriminator, and why you must check it when loading by hand.
2. **`try_from_slice` rejects trailing bytes**, but `deserialize(&mut &data[..])` does not. Know which one the code uses.

**Exercise 2.3** asks you to predict the Borsh length of an account. **Exercise 3.1** adds a discriminator.

> **Later:** type cosplay exists because Borsh carries no type name. [01, Part A](./01-solana-foundations.md#part-a-rust-applied-to-solana-types) adds discriminators and zero-copy layouts; [04 §1.3](./04-advanced-security-and-exploits.md#13-account-confusion-and-type-cosplay) is the bug class.

### 10.1 Going deeper: reading Borsh bytes by hand

**Why it matters.** In an audit you often have raw account bytes or instruction data and need to know what they mean, or you need to craft bytes for a test that a normal client would never send. Being able to read Borsh by eye is a core skill.

**In plain words.** Encode each field in order, using the table above. Enums write a 1-byte variant index first; `String` and `Vec` write a 4-byte little-endian length first; `Option` writes `0` or `1` first.

```rust
// runnable (needs `borsh = { version = "1", features = ["derive"] }`)
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
enum Ix {
    Init,
    Deposit { amount: u64 },
    SetName(String),
}

#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
struct Flags {
    on: bool,
    limit: Option<u16>,
}

fn main() {
    println!("{:?}", borsh::to_vec(&Ix::Init).unwrap());
    println!("{:?}", borsh::to_vec(&Ix::Deposit { amount: 258 }).unwrap());
    println!("{:?}", borsh::to_vec(&Ix::SetName("ab".into())).unwrap());
    println!("{:?}", borsh::to_vec(&Flags { on: true, limit: None }).unwrap());
    println!("{:?}", borsh::to_vec(&Flags { on: false, limit: Some(1) }).unwrap());

    let mut bytes = borsh::to_vec(&Ix::Deposit { amount: 5 }).unwrap();
    bytes.push(0xAA); // one stray byte at the end
    println!("try_from_slice rejects it: {}", Ix::try_from_slice(&bytes).is_err());
    let mut cursor: &[u8] = &bytes;
    let v = Ix::deserialize(&mut cursor).unwrap();
    println!("deserialize accepts it: {v:?}, {} byte(s) left over", cursor.len());

    println!("bool from byte 2 is rejected: {}", bool::try_from_slice(&[2]).is_err());
    println!("enum tag 9 is rejected: {}", Ix::try_from_slice(&[9]).is_err());
}
```

Output:

```text
[0]
[1, 2, 1, 0, 0, 0, 0, 0, 0]
[2, 2, 0, 0, 0, 97, 98]
[1, 0]
[0, 1, 1, 0]
try_from_slice rejects it: true
deserialize accepts it: Deposit { amount: 5 }, 1 byte(s) left over
bool from byte 2 is rejected: true
enum tag 9 is rejected: true
```

Reading the first lines:

- `Ix::Init` is variant 0 with no fields: `[0]`.
- `Ix::Deposit { amount: 258 }` is variant 1, then `258` as 8 little-endian bytes: `258 = 0x0102`, so `[2, 1, 0, 0, 0, 0, 0, 0]` after the tag.
- `Ix::SetName("ab")` is variant 2, length `2` as a `u32` (`[2, 0, 0, 0]`), then the UTF-8 bytes `97, 98`.
- `Flags { on: false, limit: Some(1) }` is `0` (false), `1` (Some), then `1u16` as `[1, 0]`.

**Strictness.** Borsh rejects some invalid input on its own: a `bool` byte other than 0 or 1, an unknown enum tag, a length prefix longer than the remaining data, and (with `try_from_slice`) trailing bytes. It **does not** check meaning: any 8 bytes are a valid `u64`, and any 32 bytes are a valid `Pubkey`. Those checks are yours.

**Common mistakes.**

- Using `deserialize(&mut slice)` on account data and assuming leftover bytes are an error. They are not: check `slice.is_empty()` yourself if it matters. (Anchor accounts are often allocated larger than their content, so leftovers are normal there.)
- Changing field order or types in a deployed account struct. Every existing account still has the old layout; reads now decode garbage.
- Using a `Vec` or `String` in account state without a maximum length. The account size is fixed at creation, so the maximum must be decided up front (guide 02, `InitSpace`).

**Try it.** Predict the bytes of `Flags { on: true, limit: Some(258) }` and of `Ix::SetName(String::new())` before running them.

**Exercise 2.3** (`borsh_len`) asks for an `Account`'s exact encoded length; predict it with the table first, then make the function prove it.

## 11. Testing: unit, property and adversarial

```rust
// snippet
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_moves_funds() {
        // arrange, act, assert
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn overflow_panics_in_debug() {
        let _ = u64::MAX + std::hint::black_box(1);
    }
}
```

- **Unit tests** live next to the code in a `#[cfg(test)]` module. **Integration tests** live in `tests/` and use only the public API.
- **Property tests** ([`proptest`](https://docs.rs/proptest)) generate thousands of random inputs and check an invariant: "the decoder never panics", "lamports are conserved", "a round trip never makes money".
- **Adversarial tests** are hand-written attacks: the wrong account type, the same account twice, `u64::MAX`, empty data, trailing bytes. In security work, the test that *fails before the fix and passes after* is the proof of a finding.

The exercise crate uses all three. Run `cargo test -p solutions` to see them pass.

**On Solana:** program tests run the compiled program in an in-process VM such as [LiteSVM](https://github.com/LiteSVM/litesvm) or [Mollusk](https://github.com/anza-xyz/mollusk). Guide 01 writes your first exploit test with LiteSVM.

### 11.1 Going deeper: running and writing tests

**Why it matters.** In security work, a test is how you *prove* a claim. "This decoder can panic" becomes a test that fails; "this fix works" becomes the same test passing. The exercise crates are built this way, and so are real audit reports' proof-of-concept tests.

**Where tests live.**

```text
my_crate/
├── src/lib.rs        // #[cfg(test)] mod tests { ... }  unit tests, can see private items
└── tests/basic.rs    // integration tests: only the crate's public API, compiled as a separate crate
```

`#[cfg(test)]` means "compile this only for `cargo test`". Inside the module, `use super::*;` brings the parent's items into scope, including private ones.

**A complete example** with a normal test, a test that returns `Result`, a `should_panic` test and a property test:

```rust
// runnable with `cargo test` (needs `proptest = "1"` in `[dev-dependencies]`; run with `cargo test`)
/// Fee in basis points, rounded up. `None` on overflow.
pub fn fee(amount: u64, bps: u64) -> Option<u64> {
    Some(amount.checked_mul(bps)?.div_ceil(10_000))
}

fn main() {
    println!("{:?}", fee(10_000, 30));
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn thirty_bps_of_ten_thousand() {
        assert_eq!(fee(10_000, 30), Some(30));
    }

    #[test]
    fn overflow_is_none() {
        assert_eq!(fee(u64::MAX, 2), None, "u64::MAX * 2 must not wrap");
    }

    // A test can return Result: `Err` fails the test with that message.
    #[test]
    fn dust_still_pays() -> Result<(), String> {
        let f = fee(1, 30).ok_or("overflow")?;
        if f == 1 { Ok(()) } else { Err(format!("got {f}")) }
    }

    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn raw_add_panics_in_debug() {
        let x = std::hint::black_box(u64::MAX);
        let _ = x + 1;
    }

    proptest! {
        // 256 random cases by default; on failure proptest shrinks to a minimal input.
        #[test]
        fn fee_never_exceeds_amount(a in 0u64..1_000_000_000, bps in 0u64..=10_000) {
            prop_assert!(fee(a, bps).unwrap() <= a);
        }
    }
}
```

`cargo test -- --test-threads=1` output:

```text
running 5 tests
test tests::dust_still_pays ... ok
test tests::fee_never_exceeds_amount ... ok
test tests::overflow_is_none ... ok
test tests::raw_add_panics_in_debug - should panic ... ok
test tests::thirty_bps_of_ten_thousand ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Running a subset.** The argument after `cargo test` is a substring filter on test names, and arguments after `--` go to the test binary:

```bash
cargo test fee_                    # only tests whose name contains "fee_"
cargo test -p starter l2_1         # the exercise convention: level 2, exercise 1
cargo test -- --nocapture          # show println! output from passing tests too
cargo test -- --test-threads=1     # run one at a time, in a stable order
```

**Property tests.** A `proptest!` test runs the body with 256 random inputs drawn from the strategies you give (`0u64..1_000`, `any::<u64>()`, `proptest::collection::vec(...)`). If one fails, proptest **shrinks** it to the smallest input that still fails and prints it. It also saves the seed in a `*.proptest-regressions` file so the next run tries that case first. Good properties for financial code: "never panics", "total supply is conserved", "a round trip never makes money", "a failed call changes nothing".

**Common mistakes.**

- Only testing the happy path. Every error branch deserves at least one test that hits it.
- `assert!(result.is_err())` when the *kind* of error matters. Compare with the exact variant (`assert_eq!(result, Err(VaultError::Overflow))`), so a test can't pass for the wrong reason.
- `#[should_panic]` without `expected = "..."`. Any panic, even an unrelated one, would pass the test.

**Try it.** Add a property test to `g00_testing` that checks `fee(a, bps)` is never below the exact fee: `fee * 10_000 >= a * bps` (compute both sides in `u128`).

**All exercises** in this guide come with this kind of suite. Run `cargo test -p starter l1_` to see Level 1's tests, and read `starter/tests/exercises.rs` to see what each one checks.

## 12. `unsafe` and `no_std`: recognition only

`unsafe` blocks let code dereference raw pointers, call `unsafe fn`s and reinterpret memory. Inside them the compiler no longer proves memory safety, so you must. High-performance Solana frameworks (for example [Pinocchio](https://github.com/anza-xyz/pinocchio)) and zero-copy account types use `unsafe` to read the input buffer without copying.

You don't need to write `unsafe` yet. You need to recognize it and read it slowly, checking bounds, alignment and aliasing (two `&mut` to the same bytes) line by line.

`#![no_std]` crates don't link the standard library; on-chain programs often avoid allocation because the default heap is small (32 KiB). Expect fixed-size arrays, slices and manual parsing instead of `Vec` and `String`.

## 13. Rust security for on-chain code

Everything above is ordinary Rust. This section is the security lens on it: the Rust-level mistakes that turn into findings in Solana programs, and the tools that catch them. Guide 04 (§1.16) shows how each one looks in a real program.

### 13.1 Integer overflow: make it impossible to forget

- `cargo build` (debug) panics on overflow; `cargo build --release` **wraps silently** unless the profile says otherwise. On-chain programs are built in release mode, so every program crate needs:

  ```toml
  [profile.release]
  overflow-checks = true
  ```

  Anchor's workspace template sets this; audits still find it removed or missing in hand-made workspaces. Check the **workspace root** `Cargo.toml`, because profiles in member crates are ignored.
- Even with overflow checks on, an overflow is a **panic** (see 13.2). For values an attacker influences, use `checked_add` / `checked_sub` / `checked_mul` / `checked_div` and return a specific error. Use `saturating_*` only where clamping is the intended behaviour (it rarely is for balances) and `wrapping_*` only where wrapping is the point (hashes, counters designed to roll over).
- `checked_div` also catches **division by zero**, and `checked_rem` the same for `%`. Signed types add one more trap: `i64::MIN / -1` overflows.

### 13.2 Panics are a denial of service

A panic in a Solana program aborts the transaction. That's not memory-unsafe, but it is a bug class:

- If a **user** can trigger it, they can only hurt themselves, unless the panicking path is one **other users depend on**: a liquidation, a crank, a settlement, a withdrawal from a shared vault. One poisoned account that makes `liquidate` panic can freeze a market.
- A panic gives the caller nothing to act on. A specific error code is debuggable; `Program failed to complete` is not.

Panic sources to grep for in program code:

| Pattern | Why it panics | Use instead |
| --- | --- | --- |
| `.unwrap()`, `.expect("…")` | `None` / `Err` | `?` with `.ok_or(MyError::…)` |
| `a[i]`, `&data[a..b]` | Out-of-bounds index or slice | `.get(i)`, `.get(a..b)`, then `ok_or` |
| `a + b`, `a * b`, `a - b` with overflow checks on | Overflow | `checked_*` |
| `a / b`, `a % b` | `b == 0` | `checked_div`, `checked_rem` |
| `x.borrow_mut()` on a `RefCell` | Already borrowed (see 13.6) | `try_borrow_mut()?` |
| `unreachable!()`, `panic!()`, `todo!()`, `assert!` | By design | `require!` / return an error |
| `u64::try_from(x).unwrap()` | Value doesn't fit | `.map_err(|_| MyError::Overflow)?` |

`unwrap()` is fine in tests, build scripts and on values that are provably infallible (and then `expect("why this can't fail")` documents the proof).

### 13.3 Casts truncate silently

`as` between integer types never fails; it truncates or reinterprets bits.

```rust
// runnable
fn main() {
    let big: u128 = 1 << 64;
    assert_eq!(big as u64, 0);               // high bits dropped
    assert_eq!(-1i64 as u64, u64::MAX);      // sign reinterpreted
    assert_eq!(300u16 as u8, 44);            // 300 mod 256
    assert_eq!(u64::MAX as i64, -1);         // wraps negative
    assert!(u64::try_from(big).is_err());    // the safe way
    println!("all casts behaved as documented");
}
```

Typical bug: compute in `u128` to avoid overflow, then `as u64` at the end, quietly turning a huge result into a small one. Use `u64::try_from(x)`. Float-to-int `as` casts saturate (and `NaN` becomes `0`); avoid floats in on-chain math altogether, since results must be deterministic and exact.

### 13.4 Precision and rounding direction

Integer division rounds toward zero, so **every division picks a winner**. Pick it on purpose:

- **Round against the user, in favour of the protocol.** Shares minted: down. Assets paid out: down. Debt owed and fees charged: **up**.
- Rounding up needs an explicit ceiling division:

  ```rust
  // snippet: ceil(a / b) without overflow, b > 0
  fn div_ceil(a: u128, b: u128) -> Option<u128> {
      a.checked_add(b.checked_sub(1)?)?.checked_div(b)
  }
  // (Rust 1.73+ also has u128::div_ceil for unsigned types; it panics if b == 0.)
  ```

- **Multiply before you divide**, in a wider type: `a * b / c`, not `a / c * b`. The second loses up to `c - 1` units every time.
- **Precision loss compounds.** A fee that rounds to zero on small amounts can be dodged by splitting one big trade into many small ones. Check: is there a minimum amount, or does the fee round up?
- Fixed-point accumulators (`reward_per_share`) need a scale factor (for example `1e12`) large enough that per-step rounding is negligible, and `u128` to hold it.

### 13.5 Deserialization pitfalls

Instruction data and account data are attacker-controlled bytes. Treat the decoder as attack surface:

- **No type information.** Borsh decodes any bytes of the right shape (see §10). Check a discriminator or kind tag before trusting the type.
- **Trailing bytes.** `T::try_from_slice(data)` errors if bytes are left over; `T::deserialize(&mut &data[..])` does not. Accepting trailing bytes can let two different inputs mean the same thing.
- **Length prefixes are untrusted.** A `Vec<T>` or `String` starts with a `u32` length the attacker chooses. Bound the length *before* allocating, and never call `Vec::with_capacity(untrusted_len)` yourself. On a 32 KiB heap (13.7), a large allocation fails the transaction.
- **Enum tags.** An unknown variant byte must be an error, not a fallthrough to a default branch.
- **Layout changes.** Adding a field in the middle of an account struct shifts every later field. Existing accounts then decode into garbage. Append fields at the end, version your accounts, and migrate explicitly.
- **`bool` and `Option`.** Borsh requires `0` or `1`; a hand-written decoder that treats any non-zero byte as `true` creates many encodings of one value.

### 13.6 `RefCell` borrow panics in `AccountInfo`

`AccountInfo::data` and `::lamports` are `Rc<RefCell<…>>` (§8). Three ways this bites:

1. **Same account passed twice.** Two `AccountInfo`s share one `RefCell`. Calling `borrow_mut()` on both panics; `try_borrow_mut()` returns `AccountBorrowFailed`. Either way, check `a.key != b.key` first when two accounts must differ.
2. **Holding a borrow across a CPI.** The runtime-side CPI code needs to borrow the accounts you pass. If your code still holds a `RefMut` on one of them, the CPI fails. Drop borrows (end the scope) before `invoke`/`invoke_signed`.
3. **Holding a borrow while calling a helper that borrows again** panics at runtime even though it compiles.

```rust
// snippet: scope the borrow so it ends before the CPI
{
    let mut data = vault_info.try_borrow_mut_data()?;
    data[0] = 1;
} // RefMut dropped here
invoke_signed(&ix, &accounts, &[seeds])?;
```

### 13.7 SBF stack, heap and compute limits

Solana programs run in the SBF virtual machine with hard limits (defaults; check current docs for your cluster version):

| Limit | Default | How it fails | Mitigation |
| --- | --- | --- | --- |
| Stack frame | 4 KiB per call frame | Build warns "Stack offset … exceeded max offset"; at runtime, an access violation | Avoid large structs and arrays on the stack: `Box` them, use zero-copy accounts, pass references |
| Call depth | 64 frames | Runtime error | Avoid deep recursion |
| Heap | 32 KiB, bump allocator that **never frees** | Allocation failure aborts the transaction | Avoid allocations in loops; `ComputeBudget` `RequestHeapFrame` can raise it (up to 256 KiB), but the program must be built with an allocator that uses it |
| Compute | 200,000 CU per instruction by default; 1,400,000 per transaction max | `exceeded CUs meter` error | Bound every loop; see 13.8 |

Take the build-time stack warning seriously: it compiles, and then fails in production.

### 13.8 Compute-budget DoS

Every instruction has a compute budget. If an attacker can make an instruction you rely on cost more than the budget, nobody can run it:

- **Unbounded loops** over user-growable data: a `Vec` in an account that anyone can push to, an order book with no cap, `remaining_accounts` of any length.
- **Per-user iteration** in a global instruction (distributing rewards to every staker in one call).
- **Expensive operations in a loop**: `find_program_address` (up to 255 hashes each), logging (`msg!` with formatting), deserializing large accounts.

Fixes: cap collection sizes on write, paginate global work across transactions, store canonical bumps instead of re-deriving, and use zero-copy for large accounts. Measure with LiteSVM or Mollusk, which report compute units per instruction.

### 13.9 `unsafe` and undefined behaviour

`unsafe` doesn't turn checks off; it lets you do five things the compiler can't verify (dereference raw pointers, call `unsafe fn`s, access mutable statics, implement `unsafe` traits, access union fields). If you get them wrong, the result is **undefined behaviour (UB)**: the optimizer may assume it never happens and produce code that does anything. Typical UB in program code:

- **Misaligned reads.** Casting `&[u8]` to `&MyStruct` with `as *const` assumes alignment the data may not have. Use [`bytemuck`](https://docs.rs/bytemuck) (`try_from_bytes` checks size and alignment; `pod_read_unaligned` copies safely) instead of raw casts.
- **Aliasing.** Creating two `&mut` to the same bytes, for example from the same account passed twice, is UB even if you never write through one of them.
- **Invalid values.** A `bool` that isn't 0/1, an enum with an unknown discriminant, or a reference that's null is UB the moment it exists. Don't transmute untrusted bytes into types with invalid bit patterns; `bytemuck::Pod` only allows types where every bit pattern is valid.
- **Out-of-bounds** pointer arithmetic, and **uninitialized memory** read through `MaybeUninit::assume_init` too early.

Audit `unsafe` blocks line by line, demand a `// SAFETY:` comment that states the invariant, and run tests under [Miri](https://github.com/rust-lang/miri) (`cargo +nightly miri test`), which detects many kinds of UB in host-side tests.

### 13.10 Dependencies and the supply chain

Your program's security includes every crate it compiles.

- **Commit `Cargo.lock`** and build with `--locked` in CI, so a new release of a dependency can't sneak in between review and deploy.
- **Pin and review** versions of security-critical crates; read the changelog before bumping. Prefer the official `solana-*`, `spl-*`/`solana-program/*` and Anchor crates over look-alike names (typosquatting is real on crates.io).
- **[`cargo audit`](https://github.com/rustsec/rustsec/tree/main/cargo-audit)** checks `Cargo.lock` against the RustSec advisory database. **[`cargo deny`](https://github.com/EmbarkStudios/cargo-deny)** adds policies: banned crates, allowed licenses, allowed registries and git sources, duplicate versions.

  ```bash
  cargo install cargo-audit cargo-deny --locked
  cargo audit
  cargo deny init && cargo deny check advisories bans licenses sources
  ```

- `build.rs` scripts and procedural macros run **arbitrary code on your machine at build time**. Review new ones, and keep deploy keys off the machine that builds untrusted code.
- Publish **verifiable builds** so users can check the deployed bytecode matches the source (guide 04, §1.15).

### 13.11 Clippy lints for security

`cargo clippy` with the default lints catches style and correctness issues. A handful of opt-in lints turn the rules of this section into compiler errors. Add to the program crate's `Cargo.toml` (Rust 1.74+):

```toml
[lints.clippy]
arithmetic_side_effects = "deny"   # +, -, *, / that can overflow or panic
cast_possible_truncation = "deny"  # u128 -> u64 with `as`
cast_possible_wrap = "deny"        # u64 -> i64 with `as`
cast_sign_loss = "deny"            # i64 -> u64 with `as`
unwrap_used = "deny"
expect_used = "warn"
indexing_slicing = "deny"          # a[i], &a[x..y]
panic = "deny"
integer_division = "warn"          # makes every rounding decision visible
```

These are noisy on purpose. Allow them locally with `#[allow(clippy::…)]` plus a comment where a case is provably safe; that comment is exactly what a reviewer wants to read. Run `cargo clippy --all-targets -- -D warnings` in CI.

### 13.12 Property tests and fuzzing

Unit tests check the cases you thought of. Property tests and fuzzers find the ones you didn't.

- **[`proptest`](https://docs.rs/proptest)**: random structured inputs plus shrinking to a minimal failing case. Ideal for math invariants ("deposit then withdraw never profits", "sum of balances is conserved") and decoders ("never panics"). The exercise crate in this guide uses it.
- **[`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz)**: coverage-guided fuzzing with libFuzzer (needs nightly). Point it at pure functions such as instruction decoders and math libraries:

  ```bash
  cargo install cargo-fuzz
  cargo fuzz init && cargo fuzz add decode
  # fuzz/fuzz_targets/decode.rs:  fuzz_target!(|data: &[u8]| { let _ = my_crate::decode_instruction(data); });
  cargo +nightly fuzz run decode
  ```

- **[Trident](https://github.com/Ackee-Blockchain/trident)** (Ackee Blockchain): a fuzzing framework for Solana programs that generates instruction sequences against your program and checks invariants you write. Use it for stateful, multi-instruction bugs.
- **Invariants first.** A fuzzer is only as good as the property it checks. Write them down: total shares ↔ total assets, no account below rent exemption, authority never changes without the old authority's signature.

### 13.13 Rust security checklist

- [ ] `overflow-checks = true` in the workspace `[profile.release]`
- [ ] No `unwrap`/`expect`/indexing/unchecked arithmetic on attacker-influenced values in program code
- [ ] No truncating `as` casts; `try_from` instead
- [ ] Every division has a deliberate rounding direction; ceiling division where the protocol must not lose
- [ ] Decoders reject trailing bytes, unknown tags and oversized length prefixes
- [ ] No `RefCell` borrow held across a CPI; duplicate accounts checked
- [ ] No large values on the stack; heap allocations bounded; loops bounded
- [ ] Every `unsafe` block has a `// SAFETY:` invariant and Miri-tested host tests
- [ ] `Cargo.lock` committed, `cargo audit` and `cargo deny` clean in CI
- [ ] Security clippy lints enabled; `cargo clippy -- -D warnings` in CI
- [ ] Property tests for math and decoders; a fuzz target for every parser

> **Later:** [04 §1.16](./04-advanced-security-and-exploits.md#116-rust-level-bugs-panics-compute-memory-and-the-supply-chain) shows how these habits become audit findings. The Rust checklist stays here; do not look for a second copy of it.

<a id="exercises"></a>
## 14. Exercises

Clone the repo, then:

```bash
cd exercises/00-rust-fundamentals
cargo test -p starter            # fails until you replace the todo!()s
cargo test -p starter l1_        # just level 1
cargo test -p solutions          # the reference answers, all green
```

The stubs you edit are in `starter/src/lib.rs`. The full test suite is in [`starter/tests/exercises.rs`](./exercises/00-rust-fundamentals/starter/tests/exercises.rs) and is also run against `solutions/`. When `starter` is green, your answers behave like the reference ones, including the property and adversarial tests.

**Capstone (spot the bug, then fix it).** The same workspace has a `capstone/` crate: a points ledger with two planted bugs from [section 13](#13-rust-security-for-on-chain-code). `cargo test -p capstone` runs `exploit_*` tests that fail with `EXPLOIT SUCCEEDED` until you find and fix both. The patched version is in `capstone-solution/`. Hints are in the [workspace README](./exercises/00-rust-fundamentals/README.md#capstone-the-points-ledger-capstone). Every guide has a workspace like this one; see the [exercises index](./exercises/README.md).

### Level 1: the basics

- [ ] **1.1 `longest`** (lifetimes, §3). Return the longer of two `&str`; on a tie return the first.
- [ ] **1.2 `total_lamports`** (iterators, overflow, §7, §9). Sum account balances; return `None` on overflow.
- [ ] **1.3 `transfer`** (borrowing, errors, §2, §5). Move lamports between two `&mut Account`. Return `InsufficientFunds { have, need }` or `Overflow`, and leave **both** accounts unchanged on any error.

<details>
<summary>Level 1 hints</summary>

- **1.1** The return type already carries the lifetime. On a tie, the first argument wins.
- **1.2** `try_fold` plus `checked_add` is enough. `None` is the overflow signal.
- **1.3** Compute both new balances before writing either one. `checked_sub` / `checked_add` give you the error cases.

</details>

<details>
<summary>Level 1 answers</summary>

```rust
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

pub fn total_lamports(accounts: &[Account]) -> Option<u64> {
    accounts.iter().try_fold(0u64, |acc, a| acc.checked_add(a.lamports))
}

pub fn transfer(from: &mut Account, to: &mut Account, amount: u64) -> Result<(), VaultError> {
    // Compute both new values first, then write: no partial updates on error.
    let new_from = from.lamports.checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds { have: from.lamports, need: amount })?;
    let new_to = to.lamports.checked_add(amount).ok_or(VaultError::Overflow)?;
    from.lamports = new_from;
    to.lamports = new_to;
    Ok(())
}
```

Why can't the caller pass the same account as `from` and `to`? Two `&mut` to one value is a compile error. On Solana the same situation *is* possible, through `RefCell` (exercise 3.3).

</details>

### Level 2: data in, data out

- [ ] **2.1 `decode_instruction`** (enums, `match`, §4). Decode `[tag, payload…]`: `0` = `Initialize` with no payload; `1` = `Deposit`, `2` = `Withdraw`, each with exactly 8 bytes of little-endian `u64`. Anything else is `InvalidInstruction`. A property test feeds it random bytes: it must never panic.
- [ ] **2.2 `top_holders`** (iterators, §7). Return the owners of the `n` richest accounts, richest first, skipping zero balances; ties keep input order.
- [ ] **2.3 `borsh_len`** (Borsh, §10). Return the serialized length of an `Account`. Predict the number before you run the test.

<details>
<summary>Level 2 hints</summary>

- **2.1** Split off the tag byte first; reject the wrong payload length. The function must never panic on random bytes.
- **2.2** Filter zeros, then a stable sort by balance descending, then `take(n)`.
- **2.3** Predict from [§10](#10-serialization-with-borsh) before you run it: a pubkey is 32 bytes, a `u64` is 8.

</details>

<details>
<summary>Level 2 answers</summary>

```rust
pub fn decode_instruction(data: &[u8]) -> Result<VaultInstruction, VaultError> {
    let (&tag, rest) = data.split_first().ok_or(VaultError::InvalidInstruction)?;
    let amount = || -> Result<u64, VaultError> {
        let bytes: [u8; 8] = rest.try_into().map_err(|_| VaultError::InvalidInstruction)?;
        Ok(u64::from_le_bytes(bytes))
    };
    match tag {
        0 if rest.is_empty() => Ok(VaultInstruction::Initialize),
        1 => Ok(VaultInstruction::Deposit { amount: amount()? }),
        2 => Ok(VaultInstruction::Withdraw { amount: amount()? }),
        _ => Err(VaultError::InvalidInstruction),
    }
}

pub fn top_holders(accounts: &[Account], n: usize) -> Vec<Pubkey> {
    let mut v: Vec<&Account> = accounts.iter().filter(|a| a.lamports > 0).collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.lamports)); // stable: ties keep input order
    v.into_iter().take(n).map(|a| a.owner).collect()
}

pub fn borsh_len(account: &Account) -> usize {
    borsh::to_vec(account).expect("Vec writer cannot fail").len() // 32 + 8 = 40
}
```

</details>

### Level 3: the security-shaped ones

- [ ] **3.1 `store` / `load`** (traits, generics, Borsh, §6, §10). `store` writes `T::DISCRIMINATOR` then the Borsh bytes. `load::<T>` rejects data whose first 8 bytes aren't `T::DISCRIMINATOR` (`WrongAccountType`) and data with trailing bytes. The tests try to load a `Config` as a `Vault`: both have the same Borsh shape, so only the discriminator can stop it.
- [ ] **3.2 `deposit_shares` / `withdraw_assets`** (integers, §9). Vault share math in `u128`, rounding **down** both ways; first depositor gets 1:1; `None` on overflow, division by zero or burning more shares than exist. A property test checks that a deposit followed by a full withdrawal never returns more than was deposited.
- [ ] **3.3 `move_lamports`** (`RefCell`, §8). Move lamports between two `&RefCell<u64>`. If both arguments are the **same cell**, return `DuplicateAccount` instead of panicking; if another borrow is held, return an error instead of panicking; never leave a partial update.

<details>
<summary>Level 3 hints</summary>

- **3.1** The discriminator is the only type tag. Reject trailing bytes (`try_from_slice` does this).
- **3.2** Work in `u128`, round down both ways, and define the first-deposit case. Return `None` rather than panic.
- **3.3** Compare the two `RefCell`s by pointer first. Use `try_borrow_mut`. Compute both new values before writing.

</details>

<details>
<summary>Level 3 answers</summary>

```rust
pub fn store<T: Discriminator + BorshSerialize>(value: &T) -> Vec<u8> {
    let mut out = T::DISCRIMINATOR.to_vec();
    value.serialize(&mut out).expect("Vec writer cannot fail");
    out
}

pub fn load<T: Discriminator + BorshDeserialize>(data: &[u8]) -> Result<T, VaultError> {
    if data.len() < 8 || data[..8] != T::DISCRIMINATOR {
        return Err(VaultError::WrongAccountType);
    }
    T::try_from_slice(&data[8..]).map_err(|_| VaultError::InvalidInstruction) // rejects trailing bytes
}

pub fn deposit_shares(amount: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    if total_shares == 0 { return Some(amount); }
    if total_assets == 0 { return None; }
    let s = (amount as u128).checked_mul(total_shares as u128)? / total_assets as u128;
    u64::try_from(s).ok()
}

pub fn withdraw_assets(shares: u64, total_assets: u64, total_shares: u64) -> Option<u64> {
    if total_shares == 0 || shares > total_shares { return None; }
    let a = (shares as u128).checked_mul(total_assets as u128)? / total_shares as u128;
    u64::try_from(a).ok()
}

pub fn move_lamports(from: &RefCell<u64>, to: &RefCell<u64>, amount: u64) -> Result<(), VaultError> {
    if std::ptr::eq(from, to) { return Err(VaultError::DuplicateAccount); }
    let mut f = from.try_borrow_mut().map_err(|_| VaultError::DuplicateAccount)?;
    let mut t = to.try_borrow_mut().map_err(|_| VaultError::DuplicateAccount)?;
    let nf = f.checked_sub(amount).ok_or(VaultError::InsufficientFunds { have: *f, need: amount })?;
    let nt = t.checked_add(amount).ok_or(VaultError::Overflow)?;
    *f = nf;
    *t = nt;
    Ok(())
}
```

Note that `deposit_shares` with a first-deposit 1:1 rule is the shape behind the well-known *first-depositor inflation* attack on share vaults. Guide 04 explains it and the usual fixes (virtual shares, minimum initial deposit).

</details>

### Level 4: spot the red flag

Each snippet is **deliberately broken** and is here so you can practise detection. Do not copy it into a program. For each one: name the bug, the input that triggers it, and the fix. No need to write an attack script.

- [ ] **4.1**

```rust
// SNIPPET for detection only. Do not deploy.
fn credit(amount: u128) -> u64 {
    amount as u64
}
```

- [ ] **4.2**

```rust
// SNIPPET for detection only. Do not deploy.
fn liquidate(position: &Position, price: u64) -> u64 {
    let feed = &position.price_feeds[0];
    let value = position.size * price;
    value / position.debt
}
```

- [ ] **4.3**

```rust
// SNIPPET for detection only. Do not deploy.
fn deposit_shares(amount: u64, total_assets: u64, total_shares: u64) -> u64 {
    amount * total_shares / total_assets
}
```

<details>
<summary>Level 4 hints</summary>

- **4.1** What happens to the high bits of a `u128`? See §13.3.
- **4.2** Three failure modes, not one: an empty `price_feeds`, a multiply that overflows in release, and `debt == 0`. See §13.2, §13.1, §9.
- **4.3** First depositor (`total_shares == 0`), overflow of the multiply, and rounding. See exercise 3.2 and §13.4.

</details>

<details>
<summary>Level 4 answers</summary>

- **4.1** `as u64` silently keeps the low 64 bits. An amount larger than `u64::MAX` is credited as a wrapped value. Fix: `u64::try_from(amount).map_err(...)`.
- **4.2** (a) `price_feeds[0]` panics when the vector is empty — a user-created position can make `liquidate` a DoS for everyone. (b) `position.size * price` overflows `u64` in a release build unless `overflow-checks = true`, and should be done in `u128` anyway. (c) `debt == 0` panics on division. Fix: `first().ok_or(...)?`, `checked_mul` in `u128` plus `try_from`, and `checked_div` (or a defined policy for zero debt). This is the shape of [04 §1.16](./04-advanced-security-and-exploits.md#116-rust-level-bugs-panics-compute-memory-and-the-supply-chain).
- **4.3** The first depositor hits division by zero; the multiply can overflow `u64`; rounding direction is implicit and not tested. Fix: the `Option`-returning `u128` version in exercise 3.2, with a defined first-deposit policy.

</details>

### Stretch

- [ ] Add a `Close` variant (tag `3`, no payload) to `decode_instruction` and extend the tests.
- [ ] Rewrite `load` with `deserialize(&mut &data[8..])` instead of `try_from_slice` and watch the trailing-bytes test fail. Explain why.
- [ ] Add `proptest` cases of your own for `top_holders` (output length ≤ `n`, output sorted).

## Self-check

1. Why does `AccountInfo` wrap its lamports in `Rc<RefCell<…>>` instead of handing out `&mut u64`?
2. What does `x as u64` do when `x: u128` is larger than `u64::MAX`? What should you use instead?
3. Two structs have identical field types. What stops one from being decoded as the other?
4. Your `Cargo.toml` has no `[profile.release]` section. What does `u64::MAX + 1` do in a release build?
5. What's the difference between `?` on a `Result` and `.unwrap()` for on-chain code?
6. Why can a panic in a liquidation instruction be a high-severity bug even though only the caller's transaction fails?
7. Which three clippy lints would you enable first for a program crate, and what does each catch?

<details>
<summary>Answers</summary>

1. The same account can be passed twice in one instruction; both `AccountInfo`s must share one buffer, so the "one mutable borrow" rule is enforced at runtime.
2. It keeps the low 64 bits and silently drops the rest. Use `u64::try_from(x)`.
3. Only a type tag such as an 8-byte discriminator, checked on load. Borsh itself carries no type information.
4. It wraps to `0`, because release builds disable overflow checks by default. Set `overflow-checks = true`.
5. `?` returns a specific, catchable error to the caller; `unwrap()` panics and aborts the transaction with a generic error.
6. Other users depend on it. If an attacker can put the market in a state where `liquidate` always panics (or runs out of compute), nobody can liquidate, and bad debt accumulates.
7. For example `arithmetic_side_effects` (overflowing or panicking arithmetic), `cast_possible_truncation` (`as` dropping bits) and `unwrap_used` (panics on `None`/`Err`); `indexing_slicing` is a strong fourth.

</details>

## Further reading

- [The Rust Book](https://doc.rust-lang.org/book/): chapters 4 (ownership), 6 (enums), 9 (errors), 10 (generics, traits, lifetimes), 13 (iterators), 15 (smart pointers)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Borsh specification](https://borsh.io)
- [`thiserror`](https://docs.rs/thiserror) and [`proptest`](https://docs.rs/proptest) docs
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/), for when you're ready to read `unsafe` seriously

---

**Next:** [01 · Solana Foundations: Rust and Solana Concepts in Code →](./01-solana-foundations.md)
