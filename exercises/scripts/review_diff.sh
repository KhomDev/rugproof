#!/usr/bin/env bash
# Review one PR-style diff: apply it to base/src/lib.rs, run the review tests
# on the patched code, then restore the base. `git apply` must succeed, or the
# patch is not a real diff (that is the point: these ship as real .patch files).
#
# Usage: exercises/scripts/review_diff.sh exercises/diff-audit changes/02-...patch
#
# Exit code is the test result on the patched code:
#   0      the patched crate passes every honest AND exploit test (diff is safe)
#   non-0  at least one test failed (the diff introduced or failed to fix a bug)
set -euo pipefail
ws="$1"
patch="$2"
cd "$ws/base"

backup="$(mktemp)"
cp src/lib.rs "$backup"
restore() { cp "$backup" src/lib.rs; rm -f "$backup"; }
trap restore EXIT

if ! git apply --check "$patch"; then
  echo "::error::$patch does not apply to base/src/lib.rs"
  exit 2
fi
git apply "$patch"

set +e
cargo test -q
status=$?
set -e
exit $status
