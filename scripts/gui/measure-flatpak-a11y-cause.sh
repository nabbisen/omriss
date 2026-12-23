#!/usr/bin/env bash
# RFC-074 §17, PR 2b: why the accessible tree of the Flatpak build has no page in it (G5), as a table of runs, each
# a RESULT line. Needs omriss installed as a Flatpak (the user installation, or FLATPAK_USER_DIR), a private session
# (scripts/gui/lib.sh) and python3 with GTK 3 and WebKit2 4.1 on the host for the first row.
#
#     bash scripts/gui/measure-flatpak-a11y-cause.sh
#
#   1 host      a bare GTK 3 + WebKitGTK window on the host: the page IS in the tree (the harness sees a page).
#   2 sandbox   the same window in omriss's sandbox: the page is NOT in the tree.
#   3 grant     the same, called by the Flatpak ID and with `--a11y-own-name=<ID>.Sandboxed.*`: the page IS in the tree.
#   4 omriss    omriss itself: the tree has no page (the gate G5).
#   5 grant     omriss with `--a11y-own-name=org.webkit.app-<sha256 of /app/bin/omriss>.Sandboxed.*`: G5 holds.
#
# Why (the a11y bus's own log, `flatpak run --log-a11y-bus`): the web process asks the accessibility bus for a name,
# `<name>.Sandboxed.WebProcess-<uuid>`, and Flatpak's proxy refuses it ("Filtering message due to arg0 ... required 3")
# unless the application is allowed to own it (`--a11y-own-name`). WebKitGTK takes <name> from the program: the GApplication's
# ID or the program name of GLib, and when it has neither a usable one, `org.webkit.app-<sha256 of the executable's path>`.
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
APP=io.github.nabbisen.omriss
probe=$(cat "$here/a11y-gtk3-webkit-probe.py")
hash=$(printf '%s' /app/bin/omriss | sha256sum | cut -d' ' -f1)
fail=0
row() { printf 'RESULT %-8s %s\n' "$1" "$2"; }
tree() { # EXPECTED(yes|no) LABEL NAME APP [ENV...] -- RUN_ARGS -- ARGS...
  local want=$1 label=$2 name=$3 app=$4; shift 4
  local out has
  out=$("$@" 2>&1) || true
  grep -q '\[document web\]' <<<"$out" && has=yes || has=no
  if [ "$has" = "$want" ]; then row "$label" "the page is in the tree: $has (as expected)"
  else row "$label" "FAIL: the page is in the tree: $has, expected $want"; fail=1; fi
}
tree yes host    - - env OMRISS_A11Y_WAIT=8 bash "$here/measure-flatpak-a11y.sh" native -c python3 -c "$probe"
tree no  sandbox - - env OMRISS_FLATPAK_RUN_ARGS='--command=python3' OMRISS_A11Y_WAIT=8 bash "$here/measure-flatpak-a11y.sh" "$APP" -c -c "$probe"
tree yes grant   - - env OMRISS_FLATPAK_RUN_ARGS="--command=python3 --env=PROGRAM_NAME=$APP --a11y-own-name=$APP.Sandboxed.*" OMRISS_A11Y_WAIT=8 \
  bash "$here/measure-flatpak-a11y.sh" "$APP" "$APP" -c "$probe"
if OMRISS_FLATPAK_A11Y=fails bash "$here/regress-flatpak.sh" access 2>&1 | grep -q 'G5 does NOT hold'; then
  row omriss "G5 does not hold without the grant (as expected)"
else row omriss "FAIL: G5 holds without the grant, or the run failed"; fail=1; fi
if OMRISS_FLATPAK_RUN_ARGS="--a11y-own-name=org.webkit.app-$hash.Sandboxed.*" OMRISS_FLATPAK_A11Y=holds bash "$here/regress-flatpak.sh" access 2>&1 | grep -q 'G5: the accessible tree holds'; then
  row grant "G5 holds with --a11y-own-name=org.webkit.app-$hash.Sandboxed.*"
else row grant "FAIL: G5 does not hold with the grant"; fail=1; fi
exit "$fail"
