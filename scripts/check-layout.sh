#!/usr/bin/env bash
# RFC-079 §3.3, §7.2: the layout check. Needs Chromium or Chrome (OMRISS_CHROMIUM names another).
#
#   scripts/check-layout.sh                  assert mode, the CI gate
#   scripts/check-layout.sh --compare [REF]  for a change of the CSS: every box with the style sheet
#                                            of REF and with this one, in one run. REF is the merge
#                                            base with origin/main unless given.
set -euo pipefail
cd "$(dirname "$0")/.."
log=$(mktemp)
base=""
trap 'rm -f "$log" $base' EXIT

# A filter that matches no test passes, so the tests that ran are counted.
run() { # FILTER AT-LEAST
  cargo test --locked -p omriss "$1" -- --ignored --nocapture 2>&1 | tee "$log"
  awk -v least="$2" '/^test result: ok\./ { passed += $4 } END { exit passed >= least ? 0 : 1 }' "$log" \
    || { echo "check-layout: fewer than $2 tests ran" >&2; exit 1; }
}

case "${1:-}" in
  "") run tests::layout_check::assert_ 7 ;;
  --compare)
    ref=${2:-$(git merge-base origin/main HEAD)}
    base=$(mktemp)
    git show "$ref:crates/app/assets/style.css" > "$base"
    echo "check-layout: comparing with the style sheet of $ref"
    OMRISS_LAYOUT_BASE_CSS=$base run tests::layout_check::compare_ 1
    ;;
  *)
    echo "usage: scripts/check-layout.sh [--compare [REF]]" >&2
    exit 2
    ;;
esac
