#!/usr/bin/env bash
# RFC-074 §23.3, PR 3c: G5 on the Flatpak of THIS machine, as measured rows, for the Flatpak versions that Linux distributions
# ship (1.14.6 on Ubuntu 24.04, 1.16.6 on Ubuntu 26.04). It changes nothing: it runs the installed application (the user
# installation, built by flatpak.yml's steps) in a private session, three ways, and prints what each saw.
#
#     bash scripts/gui/measure-flatpak-a11y-versions.sh
#
# Printed first, the facts of the machine: the Flatpak and portal versions, what the portal's `version` and `supports` say, and
# which accessibility options this Flatpak's binaries know (a string of the binary: the option is in it or it is not).
# Then one row per run, each with the proxy's rulings (`--log-a11y-bus`) and the call the web process made to the portal's
# Spawn (dbus-monitor), as RESULT lines, and the logs kept in the evidence folder (a11y-runlog-<run>.txt, a11y-spawn-<run>.txt):
#
#   forced      the manifest as it is: WEBKIT_FORCE_SANDBOX=1 (the web process goes through the portal's sandbox)
#   unforced    the variable removed (`--unset-env`; WebKit's own "=0" no longer disables the sandbox: it says so): the web process
#               starts in the application's own sandbox, which is what G5 was before PR 2c
#   disabled    WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1, the variable WebKit now names for that; the same place, said differently
#   ownname     unforced, and `--a11y-own-name=io.github.nabbisen.omriss.Sandboxed.*` (PR 2b's row 5, now under the application's own
#               ID, which PR 2c gives WebKit: a permission given on the command line, which a manifest cannot give): whether THIS
#               Flatpak has the option and what it does
#
# The exit status is 0 whatever the tree: it is a measurement, not a gate. The gate is regress-flatpak.sh access.
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
APP=io.github.nabbisen.omriss
: "${FLATPAK_USER_DIR:=$HOME/.local/share/flatpak}"; export FLATPAK_USER_DIR
row() { printf 'RESULT %-9s %s\n' "$1" "$2"; }

echo "--- the machine"
. /etc/os-release 2>/dev/null && row machine "$PRETTY_NAME, $(uname -m), kernel $(uname -r)"
row flatpak "$(flatpak --version)"
for p in flatpak xdg-desktop-portal bubblewrap xdg-dbus-proxy; do
  v=$(dpkg-query -W -f='${Version}' "$p" 2>/dev/null || rpm -q --qf '%{VERSION}' "$p" 2>/dev/null || echo "-")
  row package "$p $v"
done
portal=""
for f in /usr/libexec/flatpak-portal /usr/lib/flatpak/flatpak-portal /usr/lib/x86_64-linux-gnu/flatpak-portal /usr/lib/aarch64-linux-gnu/flatpak-portal; do
  [ -x "$f" ] && { portal=$f; break; }
done
ls -l "$portal" 2>/dev/null | cut -c1-120
for f in "$portal" "$(command -v flatpak)" /usr/lib/*/libflatpak.so.0; do
  [ -f "$f" ] || continue
  for w in a11y-own-name sandbox-a11y a11y-bus log-a11y-bus sandbox-flags; do
    if strings "$f" 2>/dev/null | grep -q -- "$w"; then row binary "$(basename "$f") knows '$w'"; else row binary "$(basename "$f") does not know '$w'"; fi
  done
  strings "$f" 2>/dev/null | grep -iE 'a11y' | sort -u | head -n 12 | sed 's/^/        /'
done
flatpak run --help 2>&1 | grep -iE 'a11y' | sed 's/^/        flatpak run --help: /'
echo "--- the portal's own answer (on the session bus of a throwaway session)"
dbus-run-session -- bash -c '
  busctl --user get-property org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak version 2>&1
  busctl --user get-property org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak supports 2>&1' \
  | sed 's/^/        portal: /' || true

run() { # NAME RUN_ARGS...
  local name=$1; shift
  echo "--- $name: flatpak run $*"
  local log="${OMRISS_GUI_EVIDENCE:-${OMRISS_GUI_WORK:-.git-exclude/tmp/gui}/evidence}" out
  # On a runner, the runtime directory is the runner's own and holds what the last row left; a private run needs it empty.
  if [ -n "${GITHUB_ACTIONS:-}" ] && [ -n "${OMRISS_GUI_RUNTIME_DIR:-}" ] && [ "${OMRISS_GUI_RUNTIME_DIR#/run/user/}" != "$OMRISS_GUI_RUNTIME_DIR" ]; then
    find "$OMRISS_GUI_RUNTIME_DIR" -mindepth 1 -maxdepth 1 -exec rm -rf {} + 2>/dev/null || true
  fi
  mkdir -p "$log"; out="$log/a11y-out-$name.txt"
  OMRISS_A11Y_LABEL="$name" OMRISS_A11Y_MONITOR=1 OMRISS_A11Y_WAIT=12 OMRISS_FLATPAK_RUN_ARGS="--log-a11y-bus $*" \
    bash "$here/measure-flatpak-a11y.sh" "$APP" omriss > "$out" 2>&1
  echo "    exit $?; its output has $(wc -l < "$out") lines:"
  grep -E '^RESULT|ABORT|FAIL|abort' "$out" | sed 's/^/      /' | cut -c1-260
  if ! grep -q '^RESULT tree' "$out"; then
    echo "    flatpak run said (the run's own log):"
    head -n 6 "${OMRISS_GUI_WORK:-/tmp}/flatpak-a11y-run.log" 2>/dev/null | cut -c1-260 | sed 's/^/      /'
  fi
  echo "    the proxy's rulings (a11y-runlog-$name.txt):"
  grep -iE 'filtering message|denied|refused|invalid|abort|Embedded|Unknown option|error:' "$log/a11y-runlog-$name.txt" 2>/dev/null | sort | uniq -c | sort -rn | head -n 14 | cut -c1-260 | sed 's/^/      /'
  echo "    Spawn calls to the portal (a11y-spawn-$name.txt):"
  grep -cE 'member=Spawn' "$log/a11y-spawn-$name.txt" 2>/dev/null | sed 's/^/      calls: /'
  # The web process's call (the second): its program and the options it passes. The environment it passes is not printed.
  awk '/member=Spawn/{n++} n>=1' "$log/a11y-spawn-$name.txt" 2>/dev/null \
    | grep -E 'WebKitWebProcess|"sandbox-[a-z0-9-]*"|sandbox-a11y|^   uint32|Sandboxed\.WebProcess|variant +uint32' | cut -c1-200 | sed 's/^ */      /'
}
run forced   --env=WEBKIT_FORCE_SANDBOX=1
run unforced --unset-env=WEBKIT_FORCE_SANDBOX
run disabled --unset-env=WEBKIT_FORCE_SANDBOX --env=WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
run ownname  --unset-env=WEBKIT_FORCE_SANDBOX "--a11y-own-name=$APP.Sandboxed.*"
exit 0
