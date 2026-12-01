#!/usr/bin/env python3
"""Generate the diff-audit .patch files from real edits, so `git apply` works.

Each change is a full replacement of `base/src/lib.rs`. This script writes the
"after" file into a scratch git repo, diffs it against the base, and saves a
unified patch under `exercises/diff-audit/changes/`. The patches are applied
by `run_review.sh`, which then runs `base/tests/review.rs` on the patched code.

Run from the repo root:
    python exercises/scripts/gen_diff_audit.py
"""
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIFF_AUDIT = ROOT / "diff-audit"
BASE = DIFF_AUDIT / "base" / "src" / "lib.rs"

# Each patch is a small, PR-style edit to base/src/lib.rs. At least one is safe
# (no behaviour change); the rest add or remove a check. The class of each is in
# the task card (`exercises/diff-audit/README.md`), not in the patch.
SAFE_REFACTOR = """
// PR "small cleanups": extract the mint+owner checks into one helper and reuse
// it in both handlers. No behaviour change: the same checks, same order.
fn check_token(acc: &TokenAccount, vault: &Vault, user: &Pubkey) -> Result<(), VaultError> {
    if acc.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if acc.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    Ok(())
}

fn check_mint_only(acc: &TokenAccount, vault: &Vault) -> Result<(), VaultError> {
    if acc.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    Ok(())
}

pub fn deposit(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    check_mint_only(vault_token, vault)?;
    check_token(user_token, vault, user)?;
    let left = user_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    user_token.amount = left;
    vault.shares = vault.shares.checked_add(amount).ok_or(VaultError::Overflow)?;
    Ok(())
}

pub fn withdraw(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    check_mint_only(vault_token, vault)?;
    check_token(user_token, vault, user)?;
    let left = vault
        .shares
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    user_token.amount = user_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    vault.shares = left;
    Ok(())
}
"""

DROPS_SIGNER = """
// PR "withdraw cleanup": the signer check "looked duplicated", so the author
// removed it from `withdraw` only. Deposit still requires it, so the tests for
// deposit stay green and only a withdrawal exploit fails.
pub fn deposit(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    if vault_token.mint != vault.mint || user_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = user_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    user_token.amount = left;
    vault.shares = vault.shares.checked_add(amount).ok_or(VaultError::Overflow)?;
    Ok(())
}

pub fn withdraw(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    let _ = user_signed; // "unused now that the guard moved", says the PR
    if vault_token.mint != vault.mint || user_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = vault
        .shares
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    user_token.amount = user_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    vault.shares = left;
    Ok(())
}
"""

# A "fix" to the foreign-token bug that checks the OWNER of the destination
# account but forgets the MINT. A same-owner, different-mint account is still
# paid; the exploit test for the wrong mint fails.
PARTIAL_FIX = """
// PR "fix foreign-token withdraw": ties the destination account to the signer.
// (It checks the owner of user_token, but not that user_token is for
// vault.mint.)
pub fn deposit(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    if vault_token.mint != vault.mint || user_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = user_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    user_token.amount = left;
    vault.shares = vault.shares.checked_add(amount).ok_or(VaultError::Overflow)?;
    Ok(())
}

pub fn withdraw(
    vault: &mut Vault,
    vault_token: &mut TokenAccount,
    user_token: &mut TokenAccount,
    user: &Pubkey,
    user_signed: bool,
    amount: u64,
) -> Result<(), VaultError> {
    if !user_signed {
        return Err(VaultError::MissingSigner);
    }
    if vault_token.mint != vault.mint {
        return Err(VaultError::MintMismatch);
    }
    // Check the destination is the signer's account, but forget its mint.
    if user_token.owner != *user {
        return Err(VaultError::WrongAccount);
    }
    let left = vault
        .shares
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    vault_token.amount = vault_token
        .amount
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientFunds)?;
    user_token.amount = user_token
        .amount
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;
    vault.shares = left;
    Ok(())
}
"""


def split_header(text):
    """Keep the crate-level `use` and type definitions; replace only the two
    handler functions with the variant's versions."""
    marker = "/// Deposit `amount`"
    i = text.index(marker)
    return text[:i]


def variant(header, body):
    return header + body.lstrip("\n")


def make_patch(name, new_text):
    """Produce a `git apply`-able unified diff without relying on blob hashes.

    We write the base and the variant to two scratch dirs laid out identically
    (`a/src/lib.rs`, `b/src/lib.rs`) and run `git diff --no-index`. `--no-index`
    emits no `index <hash>..` blobs, so the patch applies to any copy of the
    base with the same content, regardless of CRLF or repo history.
    """
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        (tmp / "a" / "src").mkdir(parents=True)
        (tmp / "b" / "src").mkdir(parents=True)
        (tmp / "a" / "src" / "lib.rs").write_text(
            BASE.read_text(encoding="utf-8"), encoding="utf-8", newline="\n"
        )
        (tmp / "b" / "src" / "lib.rs").write_text(
            new_text, encoding="utf-8", newline="\n"
        )
        proc = subprocess.run(
            ["git", "diff", "--no-index", "--no-color", "--src-prefix=a/", "--dst-prefix=b/",
             str(tmp / "a" / "src" / "lib.rs"), str(tmp / "b" / "src" / "lib.rs")],
            capture_output=True, text=True,
        )
        diff = proc.stdout
        if not diff.strip():
            raise SystemExit(f"{name}: empty diff")
        # Rewrite the temp-dir paths to repo-relative a/src/lib.rs / b/src/lib.rs.
        # Emit a BARE unified diff: no `diff --git`, no `index`, and `---`/`+++`
        # lines with a dummy timestamp so git does not try the "already applied"
        # shortcut against a blob hash. `git apply` then works purely on hunks.
        lines = []
        for line in diff.splitlines(keepends=True):
            if line.startswith("diff --git "):
                continue
            elif line.startswith("index "):
                continue
            elif line.startswith("--- "):
                lines.append("--- a/src/lib.rs\n")
            elif line.startswith("+++ "):
                lines.append("+++ b/src/lib.rs\n")
            else:
                lines.append(line)
        out_text = "".join(lines)
        out = DIFF_AUDIT / "changes" / f"{name}.patch"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(out_text, encoding="utf-8", newline="\n")
        print(f"wrote {out.relative_to(ROOT)} ({len(out_text.splitlines())} lines)")


def main():
    base = BASE.read_text(encoding="utf-8")
    header = split_header(base)
    make_patch("01-safe-refactor", variant(header, SAFE_REFACTOR))
    make_patch("02-drops-withdraw-signer", variant(header, DROPS_SIGNER))
    make_patch("03-partial-fix-owner-not-mint", variant(header, PARTIAL_FIX))


if __name__ == "__main__":
    main()
