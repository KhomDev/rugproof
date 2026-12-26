#!/usr/bin/env bash
# Prove the diff-audit changes do what they claim:
#   * the base ships with the destination-account bug (two exploit tests fail);
#   * every patch applies with `git apply` (they are real diffs);
#   * 01 is behaviour-preserving (the same tests pass and fail as on base);
#   * 02 adds a signer regression;
#   * 03 fixes the owner half only, so the wrong-mint exploit still fails.
# The per-test expectations are the grading, exactly as a reviewer grades a diff.
#
# Usage: exercises/scripts/check_diff_audit.sh exercises/diff-audit
set -euo pipefail
ws="$1"
# Resolve the workspace to an absolute path so paths stay valid after `cd`.
ws="$(cd "$ws" && pwd)"
base_src="$ws/base/src/lib.rs"
manifest="$ws/base/Cargo.toml"

backup="$(mktemp)"
cp "$base_src" "$backup"
restore() { cp "$backup" "$base_src"; rm -f "$backup"; }
trap restore EXIT

# Prints pass or fail only if exactly the named test ran. A build error, or a
# renamed test that matches nothing, is neither.
run_test() {
  local out
  out="$(cargo test --manifest-path "$manifest" --test review -- --exact "$1" 2>&1)" || true
  case "$out" in
    *"test result: ok. 1 passed; 0 failed;"*) echo pass ;;
    *"test result: FAILED. 0 passed; 1 failed;"*) echo fail ;;
    *) echo not-run ;;
  esac
}

expect() {
  local name="$1" want="$2" got
  got="$(run_test "$name")"
  if [ "$got" != "$want" ]; then
    echo "::error::$name -> $got, expected $want"
    return 1
  fi
  echo "ok: $name -> $got"
}

# The base is not clean: withdraw does not bind the destination account.
base_suite() {
  expect honest_deposit pass &&
    expect honest_withdraw pass &&
    expect exploit_unsigned_deposit_is_rejected pass &&
    expect exploit_unsigned_withdraw_is_rejected pass &&
    expect exploit_withdraw_to_foreign_token_is_rejected fail &&
    expect exploit_withdraw_to_wrong_mint_account_is_rejected fail
}

safe_refactor_suite() { base_suite; }

drops_signer_suite() {
  expect honest_deposit pass &&
    expect honest_withdraw pass &&
    expect exploit_unsigned_deposit_is_rejected pass &&
    expect exploit_unsigned_withdraw_is_rejected fail &&
    expect exploit_withdraw_to_foreign_token_is_rejected fail &&
    expect exploit_withdraw_to_wrong_mint_account_is_rejected fail
}

partial_fix_suite() {
  expect honest_deposit pass &&
    expect honest_withdraw pass &&
    expect exploit_unsigned_deposit_is_rejected pass &&
    expect exploit_unsigned_withdraw_is_rejected pass &&
    expect exploit_withdraw_to_foreign_token_is_rejected pass &&
    expect exploit_withdraw_to_wrong_mint_account_is_rejected fail
}

fail=0
echo "base (shipped weakness)"
base_suite || fail=1

check() {
  local patch="$ws/changes/$1" suite="$2"
  cp "$backup" "$base_src"
  # Apply from inside base/ so the patch's a/src/lib.rs / b/src/lib.rs resolve.
  ( cd "$ws/base" && git apply --check "$patch" && git apply "$patch" ) || {
    echo "::error::$1 does not apply to base/src/lib.rs"
    return 1
  }
  echo "after $1"
  "$suite"
}

check 01-mint-check-helper.patch safe_refactor_suite || fail=1
check 02-withdraw-cleanup.patch drops_signer_suite || fail=1
check 03-bind-destination-account.patch partial_fix_suite || fail=1
exit $fail
