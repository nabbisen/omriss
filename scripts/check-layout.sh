#!/usr/bin/env bash
# RFC-079 §3.3, §7.2: the layout check. Needs Chromium or Chrome (OMRISS_CHROMIUM names another).
#
#   scripts/check-layout.sh                  assert mode, the CI gate
#   scripts/check-layout.sh --compare [REF]  for a change of the CSS or of the markup: every box as REF
#                                            makes it (its markup, its style sheet) and as this tree
#                                            makes it, in one run (RFC-079 §8.3). REF is the merge base
#                                            with origin/main unless given.
set -euo pipefail
cd "$(dirname "$0")/.."
log=$(mktemp)
base=""
side=""
trap 'rm -f "$log" $base; if [ -n "$side" ]; then git worktree remove --force "$side/tree" 2>/dev/null || true; rm -rf "$side"; fi' EXIT

# A filter that matches no test passes, so the tests that ran are counted.
run() { # FILTER AT-LEAST
  cargo test --locked -p omriss "$1" -- --ignored --nocapture 2>&1 | tee "$log"
  awk -v least="$2" '/^test result: ok\./ { passed += $4 } END { exit passed >= least ? 0 : 1 }' "$log" \
    || { echo "check-layout: fewer than $2 tests ran" >&2; exit 1; }
}

case "${1:-}" in
  "") run tests::layout_check::assert_ 16 ;;
  --compare)
    ref=${2:-$(git merge-base origin/main HEAD)}
    base=$(mktemp)
    git show "$ref:crates/app/assets/style.css" > "$base"
    echo "check-layout: comparing with $ref: its style sheet, and the pages its code renders"
    # The base's pages come from the base's own code: a worktree of REF, with this tree's layout
    # check laid over it when REF has no dump yet (the views are then the same on both sides).
    # It is built in a target folder of its own (kept between runs, so that the dependencies are compiled
    # once): a workspace member's build is named by its path *inside* the workspace, so in the folder of
    # this tree the base's test program would take the place of this one's, and the two sides would be
    # the same program.
    side=$(mktemp -d)
    git worktree add --detach "$side/tree" "$ref" >/dev/null
    # Only when REF cannot dump its pages yet: a REF that can renders its own views with its own code, and this
    # tree's views may use what REF does not have (a command, a dialog) and would not build there.
    if ! git grep -q dump_the_pages "$ref" -- crates/app/src/tests/layout_check; then
      cp -r crates/app/src/tests/layout_check/. "$side/tree/crates/app/src/tests/layout_check/"
    fi
    OMRISS_LAYOUT_DUMP="$side/pages" CARGO_TARGET_DIR="${OMRISS_LAYOUT_BASE_TARGET:-$PWD/target/layout-base}" cargo test --locked --manifest-path "$side/tree/Cargo.toml" -p omriss \
      tests::layout_check::dump_the_pages -- --ignored --nocapture 2>&1 | tee "$log"
    awk '/^test result: ok\. 1 passed/ { ok = 1 } END { exit ok ? 0 : 1 }' "$log" \
      || { echo "check-layout: the base's pages were not written" >&2; exit 1; }
    OMRISS_LAYOUT_BASE_CSS=$base OMRISS_LAYOUT_BASE_PAGES="$side/pages" run tests::layout_check::compare_ 1
    ;;
  *)
    echo "usage: scripts/check-layout.sh [--compare [REF]]" >&2
    exit 2
    ;;
esac
