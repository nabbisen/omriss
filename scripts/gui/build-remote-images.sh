#!/usr/bin/env bash
# RFC-064 §9e.7, §9f.4: two scratch builds that break the rule "no remote image is fetched until the
# reader asks". `regress-remote-images.sh` must FAIL on each. Never shipped.
#
#     bash scripts/gui/build-remote-images.sh OUT_DIR [local|leak]
#     then: OMRISS_BIN=OUT_DIR/omriss bash scripts/gui/regress-remote-images.sh
#
#   local (the default)  the classifier says `Local` for every image destination, as if nothing waited.
#                        It fails early, at the placeholder.
#   leak                 the placeholders are drawn and counted as ever, **and** the remote `<img>` is
#                        emitted beside each. Only a check that watches the network goes red on it: the
#                        words on the page are all right. (The Windows no-request check is shown to fail on
#                        this build too: see `windows-checks.yml`, `binary-ref`.)
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working tree
# is never touched, into its own target directory (the first build compiles everything: minutes).
# Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-remote-images.sh OUT_DIR [local|leak]}
mode=${2:-local}
mkdir -p "$out"
out=$(cd "$out" && pwd)   # the build runs in another directory: OUT_DIR must not be relative
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

MODE=$mode python3 - <<'PY'
import os
p = 'crates/core/src/doc/preview.rs'
s = open(p).read()
if os.environ["MODE"] == "local":
    old = "pub fn image_destination(url: &str) -> ImageDestination {\n"
    assert s.count(old) == 1, "the classifier moved: update this script"
    s = s.replace(old, old + "    return ImageDestination::Local;\n    #[allow(unreachable_code)]\n")
elif os.environ["MODE"] == "leak":
    old = "RemoteImages::Wait { label } => {\n"
    assert s.count(old) == 1, "the waiting arm moved: update this script"
    # The arm's value becomes `<img …>` followed by the placeholder it had.
    s = s.replace(old, "RemoteImages::Wait { label } => shown() + &{\n")
else:
    raise SystemExit("the mode is local or leak")
open(p, 'w').write(s)
PY

CARGO_TARGET_DIR=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-remote-images} \
  cargo build --release --locked -p omriss
cp "${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-remote-images}/release/omriss" "$out/omriss"
echo "built $out/omriss ($mode)"
