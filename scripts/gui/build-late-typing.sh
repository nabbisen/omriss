#!/usr/bin/env bash
# RFC-090 §8.1.4: a scratch build in which a key lands between omriss deciding to write a
# field and the page writing it, on purpose. Never shipped.
#
#     bash scripts/gui/build-late-typing.sh OUT_DIR              then: regress-late-typing.sh
#     bash scripts/gui/build-late-typing.sh --delay 2500 OUT_DIR then: OMRISS_LATE=delay regress-late-typing.sh
#     bash scripts/gui/build-late-typing.sh --slow-save 2000 OUT_DIR   then: regress-late-typing.sh (a disk that is slow)
#
#   (default)     F13 arms a "Q", F14 a "7" (keys the application never binds: a test keeps it so): the next write script puts it into its field at
#                 the caret, with its `input` event, just before it compares. One-shot, and
#                 the same on every machine. It reaches a field that is about to leave.
#   --delay MS    the write script waits MS before it looks: real keys typed meanwhile are
#                 the late ones. The view is drawn while it waits, so this serves only the
#                 actions whose field stays on screen.
#
#   --slow-save MS  (with either) every save of a file stops MS after its `fsync`, as a slow disk does (RFC-090 §22: a
#                 `sync_all` on btrfs took 1.1 to 2 s now and then, and the window is held while the save runs). The
#                 scenarios must pass on it: none may assume that a save is over after a fixed time.
#   --ticker      (with either) a 16 px square in the window's top left corner that the page repaints on every animation
#                 frame, red and blue in turn, and a `LATELOG … frame gap` line for every gap of 100 ms or more between two
#                 frames the page was asked for. What `measure-save-frames.sh` watches from outside, to see whether the window
#                 draws while a save holds the application's thread (RFC-093 §3 point 5). Scratch builds only.
#   --no-close-wait  a build whose close handler does not wait for a save in flight (RFC-093 §4.5): the mutation that
#                 `regress-save.sh` must catch
#   --ref REV     build REV (a commit or a ref) instead of HEAD: the build a change is shown red on (RFC-093 §4.7: the save
#                 as it was before it left the window's thread)
#   --drop-ctrl-end  (with either) the page takes the first Ctrl+End it sees and does nothing with it, as the engine now
#                 and then does (RFC-090 §22: the key arrived with Control held and the caret did not move). A scenario
#                 must press it again, until the caret is at the end.
#   --drop-every-ctrl-end  (instead of it) the page takes **every** Ctrl+End and does nothing with it: `gui_key_retry` gives
#                 up after its presses, and `gui_key` at its first, and the failure shows its evidence (RFC-090 §24.2)
#
# Both builds **log, in the page, with times** (RFC-090 §22): every keydown (with its Control, Shift and Alt, and the field's
# selection when the page sees it, and again after the application's handlers: was it taken), every `selectionchange`, and
# the write script: when it starts, the field's selection and length, where the late key is put, what it does to the
# selection. The lines are `LATELOG <ms> <what> ...` on the console, which WebKit prints into the application's log
# (`omriss.log` in the harness's work directory; `regress-late-typing.sh` prints them when a case aborts).
#
# It builds the *committed* tree (`git archive HEAD`, or --ref) in a temporary directory, so the working
# tree is never touched, into its own target directory (the first build compiles everything:
# minutes). Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
delay=0
slow=0
drop=0
ticker=0
ref=HEAD
nowait=0
while [ $# -gt 0 ]; do
  case "$1" in
    --delay) delay=${2:?milliseconds}; shift 2 ;;
    --slow-save) slow=${2:?milliseconds}; shift 2 ;;
    --drop-ctrl-end) drop=1; shift ;;
    --drop-every-ctrl-end) drop=2; shift ;;
    --ticker) ticker=1; shift ;;
    --ref) ref=${2:?a git revision}; shift 2 ;;
    --no-close-wait) nowait=1; shift ;;
    *) break ;;
  esac
done
out=${1:?usage: build-late-typing.sh [--delay MS] [--slow-save MS] [--ticker] [--ref REV] [--no-close-wait] [--drop-ctrl-end | --drop-every-ctrl-end] OUT_DIR}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive "$ref" | tar -x -C "$tmp"
cd "$tmp"
# `git archive` stamps every file with the commit's time. A build of an older revision than the last one built would look up to
# date to cargo (its sources older than the artifacts of the newer one), and be the newer revision's code: every file is
# touched, so that what is built is what was archived.
find . -type f -exec touch {} +

DELAY=$delay SLOW=$slow DROP=$drop TICKER=$ticker NOWAIT=$nowait python3 - <<'PY'
import os

def edit(path, old, new):
    s = open(path, encoding="utf-8").read()
    assert s.count(old) == 1, f"{path} moved: update this script ({old!r})"
    open(path, "w", encoding="utf-8").write(s.replace(old, new))

delay = int(os.environ["DELAY"])
slow = int(os.environ["SLOW"])
drop = os.environ["DROP"] in ("1", "2")
every = os.environ["DROP"] == "2"
ticker = os.environ["TICKER"] == "1"

if os.environ["NOWAIT"] == "1":
    # A build whose close does not wait for a save in flight: the mutation RFC-093 §4.5's check must catch.
    edit("crates/app/src/shell/window_state.rs",
         "if crate::shell::save_flow::wait_for_saves(crate::shell::save_flow::CLOSE_WAITS) {", "if true {")

LOG = "window.__lateLog && window.__lateLog("
edit("crates/components/src/field.rs",
     "if (delay) await new Promise((resolve) => setTimeout(resolve, delay));\n",
     "if (delay) await new Promise((resolve) => setTimeout(resolve, delay));\n"
     + LOG + "'write starts', 'field=' + id, 'from=' + from, 'to=' + to, 'keep=' + keep, 'seal=' + seal, 'text=' + text.length);\n")
edit("crates/components/src/field.rs",
     "const held = field.value;\n",
     "const held = field.value;\n"
     + LOG + "'write sees', field.tagName, 'selection=' + field.selectionStart + ',' + field.selectionEnd + '/' + held.length, 'active=' + (document.activeElement === field));\n")
edit("crates/components/src/field.rs",
     "return answer('changed', held);\n}\n",
     LOG + "'write answers changed', 'held=' + held.length);\nreturn answer('changed', held);\n}\n")
edit("crates/components/src/field.rs",
     "    field.setSelectionRange(Math.min(at[0], end), Math.min(at[1], end), at[2] || 'none');\n  }\n",
     "    field.setSelectionRange(Math.min(at[0], end), Math.min(at[1], end), at[2] || 'none');\n  }\n"
     + "  " + LOG + "'write applied', 'kept=' + JSON.stringify(at), 'selection=' + field.selectionStart + ',' + field.selectionEnd + '/' + field.value.length);\n")
# The page's lines go to the application's log (WebKit prints no console): one long script on the eval channel
# sends each line, and the host prints it to stderr.
edit("crates/components/src/field.rs",
     "            let _ = document::eval(CREATED_SCRIPT);\n        });\n",
     """            let _ = document::eval(CREATED_SCRIPT);
        });
        spawn(async move {
            let mut sink = document::eval(
                "window.__lateSink = (line) => dioxus.send(line); (window.__lateBuffer || []).forEach((l) => dioxus.send(l)); window.__lateBuffer = []; await new Promise(() => {});",
            );
            while let Ok(line) = sink.recv::<String>().await {
                eprintln!("{line}");
            }
        });
""")

if slow:
    edit("crates/app/src/file/durable_write.rs", "    file.sync_all()?;\n    drop(file);",
         f"    file.sync_all()?;\n    std::thread::sleep(std::time::Duration::from_millis({slow}));\n    drop(file);")

arm = ""
if delay:
    edit("crates/components/src/field.rs", "const WRITE_DELAY_MS: u32 = 0;",
         f"const WRITE_DELAY_MS: u32 = {delay};")
else:
    edit("crates/components/src/field.rs", "const held = field.value;\n",
         """if (window.__omrissLate) {
  const late = window.__omrissLate;
  window.__omrissLate = null;
  window.__lateLog && window.__lateLog('late key', JSON.stringify(late), 'put at ' + field.selectionStart + ',' + field.selectionEnd + '/' + field.value.length);
  field.setRangeText(late, field.selectionStart, field.selectionEnd, 'end');
  field.dispatchEvent(new Event('input', { bubbles: true }));
}
const held = field.value;
""")
    arm = """<script>
addEventListener('keydown', function (e) {
  if (e.key !== 'F13' && e.key !== 'F14') return;
  // The late key is the test's and no key of the application's (RFC-081 §14: a test checks the binding table never
  // has it), so the page takes it for nothing else.
  e.preventDefault();
  window.__omrissLate = e.key === 'F13' ? 'Q' : '7';
}, true);
</script>"""

# The log of the page (RFC-090 §22), in both builds, first in the head: before any key can arrive.
logger = """<script>
(function () {
  const sel = function () {
    const f = document.activeElement;
    if (f && typeof f.selectionStart === 'number') {
      return f.tagName + '[' + f.selectionStart + ',' + f.selectionEnd + '/' + f.value.length + ']';
    }
    return f ? f.tagName : 'none';
  };
  const log = function () {
    const line = 'LATELOG ' + Math.round(performance.now()) + 'ms ' + Array.prototype.join.call(arguments, ' ');
    // To the application's own log, by the host's sink (below); until it is installed, kept.
    if (window.__lateSink) window.__lateSink(line);
    else (window.__lateBuffer = window.__lateBuffer || []).push(line);
  };
  window.__lateLog = log;
  const key = function (e) {
    return e.key + ' ctrl=' + e.ctrlKey + ' shift=' + e.shiftKey + ' alt=' + e.altKey + ' code=' + e.code;
  };
  addEventListener('keydown', function (e) { log('keydown', key(e), sel()); }, true);
  addEventListener('keydown', function (e) { log('keydown handled', e.key, 'defaultPrevented=' + e.defaultPrevented, sel()); }, false);
  addEventListener('keyup', function (e) { log('keyup', key(e), sel()); }, true);
  document.addEventListener('selectionchange', function () { log('selectionchange', sel()); });
  document.addEventListener('focusin', function (e) { log('focusin', e.target.tagName + (e.target.className ? '.' + e.target.className : '')); }, true);
  document.addEventListener('input', function (e) { log('input', e.inputType || '', e.data === null || e.data === undefined ? '' : JSON.stringify(e.data), sel()); }, true);
})();
</script>"""
dropper = """<script>
(function () {
  let dropped = false;
  addEventListener('keydown', function (e) {
    // (A real key, not an injected one: it is written with `code`, which the binding-table test does not read.)
    if (dropped || e.code !== 'End' || !e.ctrlKey) return;
    dropped = %s;
    e.preventDefault();
    window.__lateLog && window.__lateLog('Ctrl+End taken by the page, %s');
  }, true);
})();
</script>""" % (("false", "every time") if every else ("true", "once")) if drop else ""
tick = """<script>
(function () {
  const square = document.createElement('div');
  square.id = 'omriss-ticker';
  square.style.cssText = 'position:fixed;left:0;top:0;width:16px;height:16px;z-index:2147483647;pointer-events:none;background:#f00';
  document.documentElement.appendChild(square);
  let n = 0;
  let last = performance.now();
  const frame = function (t) {
    n += 1;
    square.style.background = n % 2 ? '#00f' : '#f00';
    if (t - last >= 100) window.__lateLog && window.__lateLog('frame gap', Math.round(t - last) + 'ms');
    last = t;
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
})();
</script>""" if ticker else ""
page = logger + dropper + arm + tick
edit("crates/app/src/shell/page_head.rs", "omriss_components::STARTUP_HEAD,",
     'format!("{}{}", r#"' + page + '"#, omriss_components::STARTUP_HEAD),')
PY

target=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-late-typing}
CARGO_TARGET_DIR=$target cargo build --release --locked -p omriss
cp "$target/release/omriss" "$out/omriss"
echo "built $out/omriss ($([ "$delay" != 0 ] && echo "writes delayed $delay ms" || echo 'F13/F14 land a key before the next write')$([ "$slow" != 0 ] && echo "; saves stop $slow ms after the fsync")$([ "$ticker" = 1 ] && echo "; a ticker square in the corner")$([ "$drop" = 1 ] && echo "; the first Ctrl+End is taken"))"
