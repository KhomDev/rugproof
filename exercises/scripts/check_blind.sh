#!/usr/bin/env bash
# Prove every blind target does what it claims, for one workspace:
#   * beta resists the arbitrary-CPI and substituted-account attacks,
#   * alpha resists the unsigned-authority and fake-state attacks,
#   * gamma (the zero-bug target) passes all its exploit tests, and
#   * honest_* passes on every target.
# We assert the *verdict* here; the per-attack test names live in */tests/blind.rs.
# Each target exposes `check_exploits() -> Result<(), Vec<&'static str>>`.
# Usage: exercises/scripts/check_blind.sh exercises/blind-audit
set -euo pipefail
cd "$1"

fail=0

# honest tests on every target must pass.
for p in alpha beta gamma; do
  if ! cargo test -q -p "$p" honest_ >/dev/null 2>&1; then
    echo "::error::honest_* tests failed on $p"
    fail=1
  else
    echo "ok: $p honest_* pass"
  fi
done

# Each target's check_exploits() is exercised by a hidden #[test] that we run
# here by name. A flawed target must FAIL it (some attack succeeded); the
# clean target must PASS it (no attack succeeded).
declare -A EXPECT=(
  [alpha]=fail     # two planted bugs: the exploit harness must report them
  [beta]=fail      # two planted bugs
  [gamma]=pass     # zero bugs: every attack must be rejected
)

for p in alpha beta gamma; do
  if cargo test -q -p "$p" --test blind -- --exact --ignored ci_exploits_verdict >/dev/null 2>&1; then
    got=pass
  else
    got=fail
  fi
  if [ "$got" = "${EXPECT[$p]}" ]; then
    echo "ok: $p exploit verdict = $got (expected)"
  else
    echo "::error::$p exploit verdict = $got, expected ${EXPECT[$p]}"
    fail=1
  fi
done

exit $fail
