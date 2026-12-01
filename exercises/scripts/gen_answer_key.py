#!/usr/bin/env python3
"""Regenerate exercises/blind-audit/answer-key.toml.

The key stores only salted hashes, so it can be committed to a public repo.
The *salt* must not be guessed: pass a 32-byte random hex salt from a scratch
shell (do not commit it anywhere except the key file it produces). Anyone who
reads both the key and the salt can brute-force the 16-class x few-function
space, so keep the salt out of anything but the key file it was written into.

    python3 exercises/scripts/gen_answer_key.py --salt "$(openssl rand -hex 32)"

The planted bugs are listed here, in this script, so that a maintainer can
regenerate the key. This file is the answer list; keep it in the PR for review
and do not link it from the exercise README.
"""
import argparse
import hashlib
import pathlib

# (target, [(function, bug class), ...]). A target with an empty list is the
# zero-bug target: a student who reports nothing there scores full marks.
PLANTED = {
    "alpha": [
        ("process_instruction", "missing_signer"),
        ("process_instruction", "missing_owner"),
    ],
    "beta": [
        ("deposit", "arbitrary_cpi"),
        ("deposit", "missing_relationship"),
    ],
    "gamma": [],
}


def digest(salt: str, target: str, function: str, cls: str) -> str:
    h = hashlib.sha256()
    h.update(salt.encode())
    h.update(b"\0")
    h.update(target.encode())
    h.update(b"\0")
    h.update(function.encode())
    h.update(b"\0")
    h.update(cls.encode())
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--salt", required=True)
    ap.add_argument(
        "--out",
        default=str(
            pathlib.Path(__file__).resolve().parent.parent
            / "blind-audit"
            / "answer-key.toml"
        ),
    )
    args = ap.parse_args()
    if len(args.salt) < 32:
        raise SystemExit("salt must be at least 32 hex characters")

    functions = {
        "alpha": ["process_instruction"],
        "beta": ["deposit", "withdraw"],
        "gamma": ["increment"],
    }
    lines = [
        "# Rugproof blind-audit answer key.",
        "# Salted SHA-256 hashes of (salt NUL target NUL function NUL class).",
        "# Reading this file reveals nothing about which bugs exist or how many.",
        "version = 1",
        f'salt = "{args.salt}"',
    ]
    for target in ("alpha", "beta", "gamma"):
        lines.append("")
        lines.append("[[target]]")
        lines.append(f'name = "{target}"')
        fns = ", ".join(f'"{f}"' for f in functions[target])
        lines.append(f"functions = [{fns}]")
        hs = [f'"{digest(args.salt, target, f, c)}"' for (f, c) in PLANTED[target]]
        lines.append(f"hashes = [{', '.join(hs)}]")
    pathlib.Path(args.out).write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
