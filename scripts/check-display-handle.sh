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
# RFC-089 §10.1: the reason also rests on `dioxus-desktop` never asking `tao` for a handle, and a bump of it in Cargo.lock would
# change that unseen. So it ALSO reads, with the same patterns, the locked source of every crate that depends on `tao`
# directly (today: `dioxus-desktop`). They are found by `cargo metadata --locked`, never by a list typed by hand, so a
# second crate that starts to depend on `tao` is read from that day. It fails, saying why, when
#   - cargo cannot read the lock (no cargo; a lock that is out of date, `--locked`),
#   - `tao` is not in the lock at all (the ignore has nothing to ignore: remove it, and this script with it),
#   - nothing depends on `tao` directly (the same: something moved), or
#   - the source of a dependent is not on this machine (an offline machine with no registry cannot check what it cannot read).
# Needs cargo, python3, and the registry's sources (cargo metadata fetches them; `CARGO_NET_OFFLINE=true` uses the cache).
#
# If it fails, the change reaches code the ignore's reason said nothing reaches. Do not edit the patterns to pass. Either
# do without the handle, or the ignore in deny.toml and RFC-089 §10 are decided again by the architect, because the
# reason would no longer be true. When dioxus-desktop 0.8 (tao >= 0.37.2) lands and the ignore goes, this script goes
# with it.
#
# Needs bash, grep, and for §10.1 cargo and python3.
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

# RFC-089 §10.1: the crates that depend on `tao` directly, as "NAME<TAB>VERSION<TAB>DIRECTORY" lines, from the lock.
metadata() { cargo metadata --locked --format-version 1; }
dependents() {
  local json
  json=$(metadata) || { echo "check-display-handle: cargo cannot read the lock (cargo metadata --locked failed): the dependents of tao are unknown" >&2; return 1; }
  python3 -I -c '
import json, os, sys
m = json.loads(sys.stdin.read())
pk = {p["id"]: p for p in m["packages"]}
tao = {p["id"] for p in m["packages"] if p["name"] == "tao"}
if not tao:
    sys.exit("check-display-handle: tao is not in the lock: the ignore of RUSTSEC-2026-0717 has nothing to ignore. Remove it, and this script (RFC-089 §10)")
out = set()
for n in (m.get("resolve") or {}).get("nodes", []):
    for d in n["deps"]:
        if d["pkg"] in tao:
            p = pk[n["id"]]
            out.add((p["name"], p["version"], os.path.dirname(p["manifest_path"])))
if not out:
    sys.exit("check-display-handle: tao is in the lock and nothing depends on it directly: something moved. Read RFC-089 §10.1 before changing this")
for name, version, d in sorted(out):
    print("\t".join((name, version, d)))
' <<<"$json"
}

scan_dependents() { # prints findings; exit status 1 if there are any, or if they cannot be read
  local lines name version dir found=0
  lines=$(dependents) || return 1
  [ -n "$lines" ] || { echo "check-display-handle: FAIL no crate was named as a dependent of tao" >&2; return 1; }
  while IFS=$'\t' read -r name version dir; do
    [ -n "$name" ] || continue
    if [ ! -d "$dir" ]; then
      echo "check-display-handle: FAIL the source of $name $version, a direct dependent of tao, is not on this machine ($dir): it cannot be read" >&2
      found=1; continue
    fi
    echo "check-display-handle: reading $name $version ($dir), a direct dependent of tao"
    scan "$dir" || { echo "check-display-handle: ...in $name $version, locked in Cargo.lock" >&2; found=1; }
  done <<<"$lines"
  return "$found"
}

# The whole check: omriss's own sources, and the crates that depend on tao directly. Both always run: a finding in one does not hide the other.
check_all() {
  local status=0
  scan "$PWD" || status=1
  scan_dependents || status=1
  return "$status"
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

  # RFC-089 §10.1, the dependents of tao. A lock, made up, is what `cargo metadata` is told here; the real one comes last.
  fake_meta() { # TAO(yes|no) DEPENDENT_DIR(or none) -> the JSON of a one-package lock
    python3 -I - "$1" "$2" <<'PY'
import json, sys
tao, d = sys.argv[1], sys.argv[2]
pk = [{"id": "app 1", "name": "app", "version": "1", "manifest_path": "/x/app/Cargo.toml"}]
nodes = [{"id": "app 1", "deps": []}]
if tao == "yes":
    pk.append({"id": "tao 1", "name": "tao", "version": "0.34.8", "manifest_path": "/x/tao/Cargo.toml"})
    nodes.append({"id": "tao 1", "deps": []})
    if d != "none":
        pk.append({"id": "dep 1", "name": "dep", "version": "1.2.3", "manifest_path": d + "/Cargo.toml"})
        nodes.append({"id": "dep 1", "deps": [{"pkg": "tao 1", "dep_kinds": [{"kind": None, "target": None}]}]})
print(json.dumps({"packages": pk, "resolve": {"nodes": nodes}}))
PY
  }
  dexpect() { # pass|fail NAME  (metadata() is set by the caller)
    local want=$1 name=$2 got=pass
    check_all >/dev/null 2>&1 || got=fail
    if [ "$got" = "$want" ]; then say "self-test ok: $name ($got)"; else say "self-test FAIL: $name should $want and it did $got"; fail=1; fi
  }
  real_metadata=$(declare -f metadata)
  mkdir -p "$t/dep-clean" "$t/dep-bad"
  printf 'fn f() { let _ = build_gtk(); }\n' > "$t/dep-clean/lib.rs"
  printf 'fn f() { d.set_parent(&w); }\n' > "$t/dep-bad/lib.rs"
  metadata() { fake_meta yes "$t/dep-clean"; }; dexpect pass "a dependent of tao whose source is clean"
  metadata() { fake_meta yes "$t/dep-bad"; };   dexpect fail "a dependent of tao whose source calls set_parent"
  metadata() { fake_meta yes "$t/not-there"; }; dexpect fail "a dependent of tao whose source is not on this machine"
  metadata() { fake_meta yes none; };           dexpect fail "tao in the lock and nothing depending on it"
  metadata() { fake_meta no none; };            dexpect fail "tao not in the lock (the ignore has gone)"
  metadata() { return 1; };                     dexpect fail "cargo cannot read the lock"
  metadata() { echo 'not json'; };              dexpect fail "an answer that is not the lock"
  eval "$real_metadata"
  # The red proof of §10.1: the locked dioxus-desktop, copied, with one call added.
  real=$(dependents 2>/dev/null | awk -F'\t' '$1 == "dioxus-desktop" { print $3; exit }')
  if [ -n "$real" ] && [ -d "$real" ]; then
    rm -rf "$t/dd"; cp -r "$real" "$t/dd"
    printf 'fn added() { window.set_parent(&other); }\n' >> "$t/dd/src/lib.rs"
    metadata() { fake_meta yes "$t/dd"; }; dexpect fail "the locked dioxus-desktop, copied, with one set_parent added"
    rm -rf "$t/dd"; cp -r "$real" "$t/dd"
    metadata() { fake_meta yes "$t/dd"; }; dexpect pass "the locked dioxus-desktop, copied, as it is"
    eval "$real_metadata"
  else
    say "self-test FAIL: the locked dioxus-desktop is not on this machine, so the red proof of RFC-089 §10.1 cannot be run"; fail=1
  fi

  # The real tree last: this is the check.
  if scan "$PWD"; then say "self-test ok: the real tree passes"; else say "self-test FAIL: the real tree does not pass"; fail=1; fi
  if scan_dependents; then say "self-test ok: the real lock's dependents of tao pass"; else say "self-test FAIL: the real lock's dependents of tao do not pass"; fail=1; fi
  if check_all >/dev/null 2>&1; then say "self-test ok: the whole check passes"; else say "self-test FAIL: the whole check does not pass"; fail=1; fi
  [ "$fail" = 0 ] && say "self-test ok" || exit 1
  exit 0
fi

if check_all; then
  echo "check-display-handle: no source of omriss, and none of the crates that depend on tao directly, asks for a display or window handle or calls set_parent (RFC-089 §10, §10.1)"
else
  echo "check-display-handle: what the ignore of RUSTSEC-2026-0717 says nothing reaches is reached, or cannot be read; see this script's header" >&2
  exit 1
fi
