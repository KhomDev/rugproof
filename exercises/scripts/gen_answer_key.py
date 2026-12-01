#!/usr/bin/env python3
"""Regenerate exercises/blind-audit/answer-key.toml.

The key stores only salted SHA-256 hashes and pads every target to the same
number of entries with random decoys, so glancing at the file does not reveal
which target is clean or how many bugs it has. It is *not a secret*: the salt
is in the file, and the answer space is a handful of public function names x
the fixed 16-class list, so a determined reader can brute-force it. It keeps
out casual peeking, nothing more.

The salt must not be reused across a key rewrite. Pass a fresh 32-byte hex
salt from a scratch shell:

    python3 exercises/scripts/gen_answer_key.py --salt "$(openssl rand -hex 32)"

Where the planted answers come from, in order of preference:

1. `--answers FILE`, a maintainer-only TOML file that MUST NOT be committed:

       [[target]]
       name = "alpha"
       planted = [["process_instruction", "missing_owner"], ...]

2. If `--answers` is omitted, the existing answer-key.toml is *recovered*:
   the script scans each target's `src/lib.rs` for `pub fn` names, hashes the
   known function x class pairs with the old salt, and keeps the ones that
   match. Decoy entries never match, so regeneration needs no plaintext file
   at all.

Every target is padded to the same number of hashes (`--pad`, default: the
largest real bug count) with random 32-byte decoys. A decoy can never score:
the grader only accepts classes from the fixed public list, and a decoy is a
random digest, not a hash of any (function, class) pair.
"""
import argparse
import hashlib
import pathlib
import secrets
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
BLIND = ROOT / "blind-audit"
DEFAULT_OUT = BLIND / "answer-key.toml"

# The fixed public class list, matching guide 04 Part 1 and the grader.
CLASSES = [
    "missing_signer",
    "missing_owner",
    "type_cosplay",
    "missing_relationship",
    "pda_seed_collision",
    "arbitrary_cpi",
    "reinitialization",
    "revival",
    "duplicate_accounts",
    "integer_overflow",
    "rent_drain",
    "sysvar_spoofing",
    "oracle_manipulation",
    "token2022_extension",
    "upgrade_authority",
    "rust_panic_compute",
]


def digest(salt: str, target: str, function: str, cls: str) -> str:
    # Exactly the grader's order: salt NUL target NUL function NUL class.
    h = hashlib.sha256()
    for part in (salt, target, function):
        h.update(part.encode())
        h.update(b"\0")
    h.update(cls.encode())
    return h.hexdigest()


def source_functions(target: str) -> list[str]:
    """Public function names in a target's `src/lib.rs`.

    These names are already in the public source; the key no longer carries a
    `functions` list. Only names matter here, never which of them has a bug.
    """
    path = BLIND / target / "src" / "lib.rs"
    names = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line.startswith("pub fn "):
            continue
        name = line[len("pub fn ") :].split("(", 1)[0].strip()
        if name and name not in names:
            names.append(name)
    if not names:
        raise SystemExit(f"{path}: no `pub fn` names found")
    return names


def recover_from_key(path: pathlib.Path) -> dict[str, list[list[str]]]:
    """Recover real (function, class) pairs from the existing salted key."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    salt = data["salt"]
    recovered: dict[str, list[list[str]]] = {}
    for target in data.get("target", []):
        name = target["name"]
        hashes = set(target.get("hashes", []))
        planted = []
        for function in source_functions(name):
            for cls in CLASSES:
                if digest(salt, name, function, cls) in hashes:
                    planted.append([function, cls])
        recovered[name] = planted
    return recovered


def read_answers(path: pathlib.Path) -> dict[str, list[list[str]]]:
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    out = {}
    for target in data.get("target", []):
        out[target["name"]] = [list(pair) for pair in target.get("planted", [])]
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--salt", required=True)
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    ap.add_argument("--answers", help="maintainer-only TOML; never commit it")
    ap.add_argument(
        "--pad",
        type=int,
        help="hashes per target (default: the largest real bug count)",
    )
    args = ap.parse_args()
    if len(args.salt) < 32:
        raise SystemExit("salt must be at least 32 hex characters")

    out = pathlib.Path(args.out)
    if args.answers:
        planted = read_answers(pathlib.Path(args.answers))
    else:
        if not out.exists():
            raise SystemExit(
                f"{out} does not exist; pass --answers on the first generation"
            )
        planted = recover_from_key(out)

    targets = sorted(planted)
    pad = args.pad if args.pad is not None else max(len(v) for v in planted.values())
    if pad < max(len(v) for v in planted.values()):
        raise SystemExit("--pad is smaller than a target's real bug count")

    lines = [
        "# Rugproof blind-audit answer key.",
        "# Salted SHA-256 hashes of (salt NUL target NUL function NUL class),",
        "# padded to the same LENGTH per target with random decoy entries.",
        "# Casual peeking tells you nothing; the key is not a secret (the salt",
        "# is here, and the answer space is small). See the workspace README.",
        "version = 2",
        f'salt = "{args.salt}"',
    ]
    summary = []
    for name in targets:
        real = [digest(args.salt, name, fn, cls) for fn, cls in planted[name]]
        decoys = [secrets.token_hex(32) for _ in range(pad - len(real))]
        hashes = real + decoys
        secrets.SystemRandom().shuffle(hashes)
        lines += [
            "",
            "[[target]]",
            f'name = "{name}"',
            "hashes = [" + ", ".join(f'"{h}"' for h in hashes) + "]",
        ]
        summary.append(f"{name}: {len(real)} real + {len(decoys)} decoy")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {out}")
    for line in summary:
        print(f"  {line}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
