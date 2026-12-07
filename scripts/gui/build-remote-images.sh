#!/usr/bin/env bash
# RFC-064 §9e.7: a scratch build in which the classifier says `Local` for every image destination,
# as if nothing waited. `regress-remote-images.sh` must FAIL on it. Never shipped.
#
#     bash scripts/gui/build-remote-images.sh OUT_DIR      then: OMRISS_BIN=OUT_DIR/omriss regress-remote-images.sh
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working tree
# is never touched, into its own target directory (the first build compiles everything: minutes).
# Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-remote-images.sh OUT_DIR}
mkdir -p "$out"
out=$(cd "$out" && pwd)   # the build runs in another directory: OUT_DIR must not be relative
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

python3 - <<'PY'
p = 'crates/core/src/doc/preview.rs'
s = open(p).read()
old = "pub fn image_destination(url: &str) -> ImageDestination {\n"
assert s.count(old) == 1, "the classifier moved: update this script"
s = s.replace(old, old + "    return ImageDestination::Local;\n    #[allow(unreachable_code)]\n")
open(p, 'w').write(s)
PY

CARGO_TARGET_DIR=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-remote-images} \
  cargo build --release --locked -p omriss
cp "${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-remote-images}/release/omriss" "$out/omriss"
echo "built $out/omriss (every image destination is Local)"
