#!/usr/bin/env bash
# Prove the invariant capstone is solvable and well-formed, in the style of
# check_capstone.sh:
#   * the reference invariant (in `solution/`) FAILS on the flawed vault and
#     PASSES on the fixed vault (both obligations the student must meet);
#   * the flawed and fixed vaults really diverge;
#   * the student crate compiles (its tests fail until an invariant is written).
#
# Usage: exercises/scripts/check_invariant.sh exercises/invariant
set -euo pipefail
cd "$1"

# 1. Reference solution meets BOTH obligations, and the vaults differ.
cargo test -q -p solution
echo "ok: reference invariant fails on flawed, holds on fixed"

# 2. Flawed and fixed crates compile on their own.
cargo build -q -p flawed -p fixed
echo "ok: flawed and fixed compile"

# 3. The student crate compiles (its tests are expected to fail: todo!()).
cargo test -q -p invariant --no-run >/dev/null
echo "ok: student crate compiles"

# 4. Sanity: the student's tests must FAIL as shipped (an unwritten invariant
#    cannot satisfy the obligations). This is the capstone analogue of "the
#    exploit tests fail on the vulnerable crate".
if cargo test -q -p invariant >/dev/null 2>&1; then
  echo "::error::the student crate passes with no invariant written"
  exit 1
fi
echo "ok: student crate fails until an invariant is written"
