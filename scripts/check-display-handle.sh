#!/usr/bin/env bash
# RFC-089 §10: the reason RUSTSEC-2026-0717 is ignored in deny.toml stays true by construction.
#
# The advisory: `tao` 0.34.8's functions that return a raw display handle call `XOpenDisplay` on X11 and do not check for
# null. It is ignored because nothing in omriss reaches it: the web view is built with `build_gtk`, and the only way `rfd`
# asks for a display handle is `set_parent`, which nothing calls. A reading of the sources ages the day someone adds a
# line; this script does not. It fails when omriss's own sources (and the one crate under vendor/) call `set_parent` on a
# dialog, ask any window or event loop for a display or window handle, name the types of `raw-window-handle`, or touch Xlib.
#
#   scripts/check-display-handle.sh              check the tree
#   scripts/check-display-handle.sh --self-test  each pattern shown caught, and a clean tree shown passing
#
# What it scans: every `*.rs` and `Cargo.toml` of the repository except target/, .git/ and .git-exclude/. Comments are
# scanned too: a sentence that names `set_parent` has to be worded otherwise, which costs a minute and leaves no hole for
# code that a comment parser would miss.
#
# If it fails, the change reaches code the ignore's reason said nothing reaches. Do not edit the patterns to pass. Either
# do without the handle, or the ignore in deny.toml and RFC-089 §10 are decided again by the architect, because the
# reason would no longer be true. When dioxus-desktop 0.8 (tao >= 0.37.2) lands and the ignore goes, this script goes
# with it.
#
# Needs bash and grep only.
set -uo pipefail
cd "$(dirname "$0")/.."

# NAME|extended regular expression. A name is matched as a whole word: `set_parent_id` is not `set_parent`.
W='(^|[^A-Za-z0-9_])'
E='([^A-Za-z0-9_]|$)'
patterns=(
  "rfd's set_parent (the dialog's only way to a display handle)|${W}set_parent${E}"
  "a parent window for a dialog or a view (with_parent, set_parent_window, with_parent_window)|${W}(with_parent|with_parent_window|set_parent_window)${E}"
  "raw_display_handle()|${W}raw_display_handle${E}"
  "raw_window_handle()|${W}raw_window_handle${E}"
  "display_handle()|${W}display_handle${E}"
  "window_handle()|${W}window_handle${E}"
  "the handle types (HasDisplayHandle, RawWindowHandle, DisplayHandle, ...)|${W}(Has)?(Raw)?(Display|Window)Handle${E}"
  "the raw-window-handle crate (a dependency, or a path)|raw-window-handle|raw_window_handle::"
  "Xlib (XOpenDisplay, xlib_display)|${W}(XOpenDisplay|xlib_display)${E}"
)

scan() { # ROOT -> prints findings; exit status 1 if there are any
  local root=$1 found=0 entry name re out
  for entry in "${patterns[@]}"; do
    name=${entry%%|*}
    re=${entry#*|}
    out=$(find "$root" \( -path "$root/target" -o -path "$root/.git" -o -path "$root/.git-exclude" \) -prune -o \
            -type f \( -name '*.rs' -o -name Cargo.toml \) -print0 \
          | xargs -0 -r grep -nE -- "$re" 2>/dev/null || true)
    if [ -n "$out" ]; then
      found=1
      echo "check-display-handle: FAIL $name:" >&2
      echo "$out" | sed 's/^/    /' >&2
    fi
  done
  return "$found"
}

if [ "${1:-}" = --self-test ]; then
  t=$(mktemp -d)
  trap 'rm -rf "$t"' EXIT
  fail=0
  say() { echo "check-display-handle: $*"; }
  # A tree to start from: code that is as close to the real one as it matters, with the words that must NOT match.
  fresh() {
    rm -rf "$t/tree"; mkdir -p "$t/tree/crates/app/src" "$t/tree/target/debug" "$t/tree/.git-exclude"
    cat > "$t/tree/crates/app/src/main.rs" <<'RS'
fn main() {
    let w = window();
    let dialog = rfd::FileDialog::new().set_title("x");
    let parent_id = 3; // set_parent_id and windows_handle are other words
    let set_parent_id = parent_id; let a_window_handler = 1;
    let _ = (w, dialog, set_parent_id, a_window_handler);
}
RS
    printf '[dependencies]\nrfd = "0.18"\n' > "$t/tree/crates/app/Cargo.toml"
  }
  expect() { # pass|fail NAME
    local want=$1 name=$2 got=pass
    scan "$t/tree" >/dev/null 2>&1 || got=fail
    if [ "$got" = "$want" ]; then say "self-test ok: $name ($got)"; else say "self-test FAIL: $name should $want and it did $got"; fail=1; fi
  }
  fresh; expect pass "the clean tree, with the words that look alike but are not them"
  try() { # NAME LINE [FILE]  -- adds a line to a source (or another file) and expects the scan to refuse it
    fresh; mkdir -p "$(dirname "$t/tree/${3:-crates/app/src/main.rs}")"
    printf '%s\n' "$2" >> "$t/tree/${3:-crates/app/src/main.rs}"; expect fail "$1"
  }
  try "dialog.set_parent(&window)" '    let d = dialog.set_parent(&w);'
  try "set_parent on an AsyncFileDialog, on its own line" '        .set_parent(&handle)'
  try "with_parent" '    let b = builder.with_parent(1);'
  try "set_parent_window" '    w.set_parent_window(1);'
  try "w.raw_display_handle()" '    let h = w.raw_display_handle();'
  try "w.raw_window_handle()" '    let h = w.raw_window_handle();'
  try "w.display_handle()" '    let h = target.display_handle();'
  try "w.window_handle()" '    let h = w.window_handle();'
  try "use of HasDisplayHandle" 'use dioxus::desktop::tao::HasDisplayHandle;'
  try "use of HasWindowHandle" 'fn f(_: &impl HasWindowHandle) {}'
  try "RawWindowHandle" 'let h: RawWindowHandle;'
  try "raw_window_handle in a path" 'use raw_window_handle::HasWindowHandle as _;'
  try "XOpenDisplay" 'unsafe { XOpenDisplay(std::ptr::null()) };'
  try "raw-window-handle as a dependency" 'raw-window-handle = "0.6"' crates/app/Cargo.toml
  try "a call in a comment (comments are scanned)" '// we call set_parent here'
  try "a call in a new file of another crate" 'fn g() { d.set_parent(&w); }' crates/core/src/lib.rs
  try "a call in a build script" 'fn main() { w.raw_display_handle(); }' build.rs
  try "CRLF line ends do not hide it" $'    let d = dialog.set_parent(&w);\r'
  fresh; printf 'fn f() { w.set_parent(1); }\n' > "$t/tree/target/debug/generated.rs"; printf 'set_parent\n' > "$t/tree/.git-exclude/note.rs"
  expect pass "target/ and .git-exclude/ are not omriss's sources"
  # The real tree last: this is the check.
  if scan "$PWD"; then say "self-test ok: the real tree passes"; else say "self-test FAIL: the real tree does not pass"; fail=1; fi
  [ "$fail" = 0 ] && say "self-test ok" || exit 1
  exit 0
fi

if scan "$PWD"; then
  echo "check-display-handle: no source of omriss asks for a display or window handle, and none calls set_parent (RFC-089 §10)"
else
  echo "check-display-handle: omriss reaches what the ignore of RUSTSEC-2026-0717 says nothing reaches; see this script's header" >&2
  exit 1
fi
