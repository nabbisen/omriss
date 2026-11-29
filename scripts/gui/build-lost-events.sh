#!/usr/bin/env bash
# RFC-088: a scratch build in which the Dioxus event encoder's bug is put back, so that the input
# event of a text area over about 624 KB is LOST again and only the guard stands between a typed
# character and the file. For proving the guard on a release candidate; never shipped.
#
#     bash scripts/gui/build-lost-events.sh [--read-fails] OUT_DIR
#
#   (default)      events are lost; the guard recovers. `regress-large-input.sh` must pass.
#   --read-fails   events are lost AND the guard's read-back throws. `OMRISS_EXPECT=refused
#                  regress-large-input.sh` must pass: Save is refused with the message.
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working
# tree is never touched (OUT_DIR gets a file named `omriss`: the harness insists on that name), and
# it builds into its own target directory (the first build compiles everything:
# minutes). Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
fails=0
[ "${1:-}" = --read-fails ] && { fails=1; shift; }
out=${1:?usage: build-lost-events.sh [--read-fails] OUT_DIR}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

js=vendor/dioxus-interpreter-js/src/js/native.js
sed -i 's/btoa(bytesToBinaryString(encoded_data))/btoa(String.fromCharCode.apply(null,Array.from(encoded_data)))/;
        s/btoa(bytesToBinaryString(contents_bytes))/btoa(String.fromCharCode.apply(null,contents_bytes))/' "$js"
# Both call sites must be back to the old line, or this build proves nothing.
[ "$(grep -o 'String.fromCharCode.apply(null' "$js" | wc -l)" -ge 3 ] || { echo "the interpreter was not reverted" >&2; exit 1; }
! grep -q 'btoa(bytesToBinaryString' "$js" || { echo "a call site still chunks" >&2; exit 1; }

if [ "$fails" = 1 ]; then
  python3 - <<'PY'
p = 'crates/components/src/input_ledger.rs'
s = open(p).read()
old = "try {\n  const areas"
assert s.count(old) == 1, "the read-back script moved: update this script"
open(p, 'w').write(s.replace(old, "try {\n  throw new Error('read-back made to fail (test build)');\n  const areas"))
PY
fi

CARGO_TARGET_DIR=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-lost-events} \
  cargo build --release --locked -p omriss
cp "${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-lost-events}/release/omriss" "$out/omriss"
echo "built $out/omriss ($([ "$fails" = 1 ] && echo 'events lost, read-back fails' || echo 'events lost'))"
