#!/usr/bin/env bash
# RFC-074 §10.1: what the `flatpak` job checks, runnable here too.
#
#   scripts/check-flatpak.sh [BUILD_DIR]
#
# Without BUILD_DIR: the manifest and the MetaInfo (flatpak-builder-lint), the desktop file (desktop-file-validate) and
# the permissions written in the manifest. With BUILD_DIR (the directory flatpak-builder built into): also the built
# result, the Exec line the sandbox needs (G3), the library `tao` links (G4), and the lint of the build directory.
#
# The lint runs from the flathub-built Flatpak `org.flatpak.Builder` (user installation), as Flathub itself does.
# One finding of the lint is expected until the release (RFC-074 §10.2) and is named below: Flathub mirrors the screenshots
# when it publishes, so a build of this tree links them at a URL, which the lint reports. Anything else fails.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
manifest=packaging/flatpak/io.github.nabbisen.omriss.yaml
desktop=packaging/linux/io.github.nabbisen.omriss.desktop
metainfo=packaging/linux/io.github.nabbisen.omriss.metainfo.xml
expected_findings='appstream-external-screenshot-url appstream-screenshots-not-mirrored-in-ostree'
build=${1:-}
fail=0
say() { printf 'check-flatpak: %s\n' "$*"; }
bad() { printf 'check-flatpak: FAIL %s\n' "$*" >&2; fail=1; }

lint() { # ARGS...
  local share=(--filesystem="$root")
  [ -n "$build" ] && share+=(--filesystem="$(cd "$build" && pwd)")
  flatpak run --user "${share[@]}" --command=flatpak-builder-lint org.flatpak.Builder "$@"
}

desktop-file-validate "$desktop" && say "the desktop file is valid" || bad "desktop-file-validate"
lint manifest "$manifest" && say "the manifest passes flatpak-builder-lint" || bad "flatpak-builder-lint manifest"
lint appstream "$metainfo" >/dev/null && say "the MetaInfo passes flatpak-builder-lint" || bad "flatpak-builder-lint appstream"

# The permissions are the whole list of RFC-074 §5.3, and nothing else (a new one is a change to that RFC).
perms=$(sed -n '/^finish-args:/,/^[^ #]/p' "$manifest" | sed -n 's/^  - \(--[^ ]*\).*/\1/p' | tr '\n' ' ')
want='--socket=wayland --socket=fallback-x11 --share=ipc --device=dri '
[ "$perms" = "$want" ] && say "the permissions are the four of RFC-074 §5.3" || bad "finish-args are '$perms', not '$want'"

if [ -n "$build" ]; then
  files="$build/files"
  grep -qx 'Exec=omriss @@u %u @@' "$files/share/applications/io.github.nabbisen.omriss.desktop" \
    && say "the built desktop file forwards files through the portal (G3)" || bad "the built Exec line is not 'omriss @@u %u @@'"
  [ -e "$files/lib/libxdo.so.3" ] && say "libxdo is in /app/lib (G4)" || bad "no /app/lib/libxdo.so.3"
  [ -x "$files/bin/omriss" ] && say "the binary is in /app/bin" || bad "no /app/bin/omriss"
  for f in share/licenses/io.github.nabbisen.omriss/LICENSE share/icons/hicolor/256x256/apps/io.github.nabbisen.omriss.png \
           share/metainfo/io.github.nabbisen.omriss.metainfo.xml; do
    [ -e "$files/$f" ] || bad "/app/$f is not installed"
  done
  # The permissions as the build recorded them: no network, no filesystem, no bus names.
  python3 -I - "$build/metadata" <<'PY' || fail=1
import sys, configparser
c = configparser.ConfigParser(strict=False, interpolation=None)
c.optionxform = str
c.read(sys.argv[1])
ctx = dict(c["Context"]) if c.has_section("Context") else {}
shared = ctx.get("shared", "")
bad = []
if "network" in shared: bad.append("shares the network")
if ctx.get("filesystems"): bad.append("has filesystem access: " + ctx["filesystems"])
if c.has_section("Session Bus Policy") or c.has_section("System Bus Policy"): bad.append("talks to a bus name")
if bad:
    print("check-flatpak: FAIL the build " + "; ".join(bad), file=sys.stderr); sys.exit(1)
print("check-flatpak: the build has no network, no filesystem access and no bus names")
PY
  out=$(lint builddir "$build" 2>&1 || true)
  found=$(printf '%s' "$out" | python3 -I -c 'import json,sys
d=json.load(sys.stdin)
print(" ".join(d.get("errors",[])+d.get("warnings",[])))' 2>/dev/null || echo "unreadable")
  extra=""
  for f in $found; do case " $expected_findings " in *" $f "*) ;; *) extra="$extra $f";; esac; done
  if [ "$found" = unreadable ]; then bad "the lint's answer could not be read: $out"
  elif [ -n "$extra" ]; then bad "flatpak-builder-lint builddir: $extra"
  else say "flatpak-builder-lint builddir: nothing but the screenshots' mirror ($found)"; fi
fi
[ "$fail" = 0 ] && say "ok" || exit 1
