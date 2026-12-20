#!/usr/bin/env bash
# 0.18.0 D.1: a scratch build in which the WebView's own undo and redo run on Ctrl+Z, Ctrl+Y and
# Ctrl+Shift+Z, as WebView2's do and WebKitGTK's do not: after the page's own handlers, unless the
# default was prevented. Without it, a Linux run cannot see the defect at all. Never shipped.
#
#     bash scripts/gui/build-engine-undo.sh OUT_DIR      then: regress-engine-undo.sh
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working tree
# is never touched, into its own target directory (the first build compiles everything: minutes).
# Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?usage: build-engine-undo.sh OUT_DIR}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

python3 - <<'PY'
p = 'crates/app/src/shell/page_head.rs'
s = open(p).read()
old = "omriss_components::STARTUP_HEAD,"
assert s.count(old) == 1, "the head moved: update this script"
# What WebView2 does by itself, put in front of the product's own head.
engine = '''<script>
addEventListener('keydown', function (e) {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.defaultPrevented) return;
  if (e.code === 'KeyZ' && !e.shiftKey) document.execCommand('undo');
  else if (e.code === 'KeyY' || e.code === 'KeyZ') document.execCommand('redo');
});
</script>'''
s = s.replace(old, 'format!("{}{}", r#"' + engine + '"#, omriss_components::STARTUP_HEAD),')
open(p, 'w').write(s)
PY

CARGO_TARGET_DIR=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-engine-undo} \
  cargo build --release --locked -p omriss
cp "${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-engine-undo}/release/omriss" "$out/omriss"
echo "built $out/omriss (the engine's undo runs unless prevented)"
