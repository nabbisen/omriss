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
# Why (read from the a11y bus's own log, `flatpak run --log-a11y-bus`, and the web process's own output): GTK 3's WebKitGTK
# (the 4.1 API) starts its web process INSIDE the application's sandbox unless the program opts in to WebKit's own sandbox
# (`webkit_web_context_set_sandbox_enabled`, or WEBKIT_FORCE_SANDBOX=1; the 6.0 API of GTK 4 always does). That web process asks
# the accessibility bus for a name, `<name>.Sandboxed.WebProcess-<uuid>`, and Flatpak's proxy refuses it ("Filtering message due
# to arg0 ... required 3") because the proxy's rules give the application only a `--call` on `<ID>.Sandboxed.*`, not the right
# to own a name; the page never attaches to the tree. `--a11y-own-name=` on the command line gives that right (rows 3 and 5),
# but a manifest's finish-args or an override only write metadata that Flatpak 1.18 does not turn into a rule (measured).
# <name> is `<application ID>` when the program has one (a GApplication's ID), and `org.webkit.app-<sha256 of the
# executable's path>` when it has not; with WebKit's sandbox on, the portal refuses the second ("Invalid sandbox a11y own
# name ... doesn't match app id") and the web process aborts. See .git-exclude/review-request/074-pr2b/README.md.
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
