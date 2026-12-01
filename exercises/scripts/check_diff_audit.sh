#!/usr/bin/env bash
# Prove the diff-audit changes do what they claim:
#   * the base crate passes on its own;
#   * every patch applies with `git apply` (they are real diffs);
#   * the safe patch keeps the review tests green, and each buggy patch makes
#     the review tests fail (that failure is the finding).
#
# Usage: exercises/scripts/check_diff_audit.sh exercises/diff-audit
set -euo pipefail
ws="$1"
# Resolve the workspace to an absolute path so paths stay valid after `cd`.
ws="$(cd "$ws" && pwd)"
base_src="$ws/base/src/lib.rs"

cargo test -q --manifest-path "$ws/base/Cargo.toml" >/dev/null
echo "ok: base crate passes"

backup="$(mktemp)"
cp "$base_src" "$backup"
restore() { cp "$backup" "$base_src"; rm -f "$backup"; }
trap restore EXIT

check() {
  local patch="$ws/changes/$1" want="$2" # want = pass | fail
  cp "$backup" "$base_src"
  # Apply from inside base/ so the patch's a/src/lib.rs / b/src/lib.rs resolve.
  ( cd "$ws/base" && git apply --check "$patch" && git apply "$patch" ) || {
    echo "::error::$1 does not apply to base/src/lib.rs"
    return 1
  }
  set +e
  cargo test -q --manifest-path "$ws/base/Cargo.toml" >/dev/null 2>&1
  local status=$?
  set -e
  local got=pass
  [ "$status" -ne 0 ] && got=fail
  if [ "$got" != "$want" ]; then
    echo "::error::$1 -> tests $got, expected $want"
    return 1
  fi
  echo "ok: $1 -> $got (expected)"
}

fail=0
check 01-safe-refactor.patch pass || fail=1
check 02-drops-withdraw-signer.patch fail || fail=1
check 03-partial-fix-owner-not-mint.patch fail || fail=1
exit $fail
