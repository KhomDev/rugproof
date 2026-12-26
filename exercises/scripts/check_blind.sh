#!/usr/bin/env bash
# Prove every blind target does what it claims, for one workspace:
#   * honest_* passes on every target, and
#   * each target's hidden exploit verdict matches what its code should do:
#     on a target with planted bugs EVERY attack must succeed, and a target
#     with none must reject every attack.
# We assert the *verdict* here; the per-attack test names live in */tests/blind.rs
# and are never printed by this script.
# Each target exposes `check_exploits() -> Result<(), Vec<&'static str>>`.
# Usage: exercises/scripts/check_blind.sh exercises/blind-audit
set -euo pipefail
cd "$1"

fail=0

if cargo test -q -p grader >/dev/null 2>&1; then
  echo "ok: grader tests pass"
else
  echo "::error::grader tests failed"
  fail=1
fi

# Prints pass or fail only if the named hidden test ran. A build error, or a
# renamed test that matches nothing, is neither.
verdict() {
  local out
  out="$(cargo test -p "$1" --test blind -- --exact --ignored "$2" 2>&1)" || true
  case "$out" in
    *"test result: ok. 1 passed; 0 failed;"*) echo pass ;;
    *"test result: FAILED. 0 passed; 1 failed;"*) echo fail ;;
    *) echo not-run ;;
  esac
}

# honest tests on every target must pass, and there must be some.
for p in alpha beta gamma; do
  honest="$(cargo test -p "$p" --test blind honest_ 2>&1)" || honest="failed"
  if ! grep -q '^test result: ok\. [1-9][0-9]* passed' <<<"$honest"; then
    echo "::error::honest_* tests failed on $p"
    fail=1
  else
    echo "ok: $p honest_* pass"
  fi
done

# Each target's check_exploits() is exercised by two hidden #[test]s that we
# run here by name. A flawed target must FAIL ci_exploits_verdict (some attack
# succeeded) and PASS ci_every_attack_succeeds (none is dead); the clean target
# the other way round.
# This table is CI's assertion, not the student-facing hint: the verdict is
# all a student ever sees.
declare -A EXPECT=(
  [alpha]=fail
  [beta]=fail
  [gamma]=pass
)

for p in alpha beta gamma; do
  got="$(verdict "$p" ci_exploits_verdict)"
  every="$(verdict "$p" ci_every_attack_succeeds)"
  if [ "${EXPECT[$p]}" = fail ]; then want_every=pass; else want_every=fail; fi
  if [ "$every" != "$want_every" ]; then
    echo "::error::$p every-attack verdict = $every, expected $want_every"
    fail=1
  fi
  if [ "$got" = "${EXPECT[$p]}" ]; then
    echo "ok: $p exploit verdict = $got (expected)"
  else
    echo "::error::$p exploit verdict = $got, expected ${EXPECT[$p]}"
    fail=1
  fi
done

exit $fail
