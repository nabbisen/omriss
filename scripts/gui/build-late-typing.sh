#!/usr/bin/env bash
# RFC-090 §8.1.4: a scratch build in which a key lands between omriss deciding to write a
# field and the page writing it, on purpose. Never shipped.
#
#     bash scripts/gui/build-late-typing.sh OUT_DIR              then: regress-late-typing.sh
#     bash scripts/gui/build-late-typing.sh --delay 2500 OUT_DIR then: OMRISS_LATE=delay regress-late-typing.sh
#
#   (default)     F9 arms a "Q", F10 a "7": the next write script puts it into its field at
#                 the caret, with its `input` event, just before it compares. One-shot, and
#                 the same on every machine. It reaches a field that is about to leave.
#   --delay MS    the write script waits MS before it looks: real keys typed meanwhile are
#                 the late ones. The view is drawn while it waits, so this serves only the
#                 actions whose field stays on screen.
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working
# tree is never touched, into its own target directory (the first build compiles everything:
# minutes). Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
delay=0
if [ "${1:-}" = --delay ]; then delay=${2:?milliseconds}; shift 2; fi
out=${1:?usage: build-late-typing.sh [--delay MS] OUT_DIR}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

DELAY=$delay python3 - <<'PY'
import os

def edit(path, old, new):
    s = open(path, encoding="utf-8").read()
    assert s.count(old) == 1, f"{path} moved: update this script ({old!r})"
    open(path, "w", encoding="utf-8").write(s.replace(old, new))

delay = int(os.environ["DELAY"])
if delay:
    edit("crates/components/src/field.rs", "const WRITE_DELAY_MS: u32 = 0;",
         f"const WRITE_DELAY_MS: u32 = {delay};")
else:
    edit("crates/components/src/field.rs", "const held = field.value;\n",
         """if (window.__omrissLate) {
  const late = window.__omrissLate;
  window.__omrissLate = null;
  field.setRangeText(late, field.selectionStart, field.selectionEnd, 'end');
  field.dispatchEvent(new Event('input', { bubbles: true }));
}
const held = field.value;
""")
    arm = """<script>
addEventListener('keydown', function (e) {
  if (e.key !== 'F9' && e.key !== 'F10') return;
  // F9 is the application's own key for the Document Map (RFC-081) and its state is kept (RFC-083): the late key is the
  // test's, and the page must not also take it for a command, or the map is hidden for the next launch of the run.
  e.preventDefault();
  e.stopImmediatePropagation();
  window.__omrissLate = e.key === 'F9' ? 'Q' : '7';
}, true);
</script>"""
    edit("crates/app/src/shell/page_head.rs", "omriss_components::STARTUP_HEAD,",
         'format!("{}{}", r#"' + arm + '"#, omriss_components::STARTUP_HEAD),')
PY

target=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-late-typing}
CARGO_TARGET_DIR=$target cargo build --release --locked -p omriss
cp "$target/release/omriss" "$out/omriss"
echo "built $out/omriss ($([ "$delay" != 0 ] && echo "writes delayed $delay ms" || echo 'F9/F10 land a key before the next write'))"
