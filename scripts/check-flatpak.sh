#!/usr/bin/env bash
# RFC-074 §10.1: what the `flatpak` job checks, runnable here too.
#
#   scripts/check-flatpak.sh [BUILD_DIR]
#   scripts/check-flatpak.sh --self-test        (the checks below, shown to fail on what they exist to refuse)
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
selftest=0
if [ "$build" = --self-test ]; then selftest=1; build=; fi
fail=0
say() { printf 'check-flatpak: %s\n' "$*"; }
bad() { printf 'check-flatpak: FAIL %s\n' "$*" >&2; fail=1; }

lint() { # ARGS...
  local share=(--filesystem="$root")
  [ -n "$build" ] && share+=(--filesystem="$(cd "$build" && pwd)")
  flatpak run --user "${share[@]}" --command=flatpak-builder-lint org.flatpak.Builder "$@"
}

# The permissions are the whole list of RFC-074 §5.3, and nothing else (a new one is a change to that RFC). Read from the
# manifest's finish-args as a person would: a quoted item, a comment after it, an item the sed of an earlier version missed.
permissions_of() { # MANIFEST -> the items of finish-args, one a line, sorted
  python3 -I - "$1" <<'PY'
import re, sys
items, inside = [], False
for line in open(sys.argv[1], encoding="utf-8"):
    if re.match(r"^finish-args:\s*(#.*)?$", line):
        inside = True
        continue
    if inside:
        if re.match(r"^\S", line) and not line.startswith("#"):
            break
        m = re.match(r"^\s+-\s+(.*)$", line)
        if m:
            item = re.sub(r"\s+#.*$", "", m.group(1)).strip()
            items.append(item.strip("'\""))
print("\n".join(sorted(items)))
PY
}
# `--require-version=1.16.0` is not a permission but is in the list on purpose: finish-args hold exactly these lines, and the version is one of
# them (RFC-074 §24.3). A missing line, or another version, is a different list.
want_permissions=$'--device=dri\n--env=GIO_USE_PROXY_RESOLVER=dummy\n--env=WEBKIT_FORCE_SANDBOX=1\n--require-version=1.16.0\n--share=ipc\n--socket=fallback-x11\n--socket=wayland'
check_permissions() { # MANIFEST
  local got; got=$(permissions_of "$1")
  [ "$got" = "$want_permissions" ]
}

# The built metadata's [Context] is exactly the four permissions: nothing quoted, nothing unexpected, no bus name
# (RFC-074 §16). `--share=network`, `--filesystem=...`, `--socket=session-bus`, `--device=all`, `--socket=pulseaudio` all
# land here and fail, whatever way the manifest wrote them.
check_metadata() { # METADATA_FILE
  python3 -I - "$1" <<'PY'
import sys, configparser
c = configparser.ConfigParser(strict=False, interpolation=None)
c.optionxform = str
c.read(sys.argv[1])
def values(section):
    return {k: sorted(set(v.split(";")) - {""}) for k, v in c[section].items()} if c.has_section(section) else {}
want = {"shared": ["ipc"], "sockets": ["fallback-x11", "wayland"], "devices": ["dri"]}
got = values("Context")
# flatpak-builder 1.4 (Ubuntu's, the CI's) writes `x11` beside `fallback-x11` "to support older Flatpak releases", and
# `fallback-x11` takes precedence (flatpak-build-finish(1)); `x11` WITHOUT `fallback-x11` is a different permission.
if "fallback-x11" in got.get("sockets", []) and "x11" in got["sockets"]:
    got["sockets"] = [s for s in got["sockets"] if s != "x11"]
bad = []
if got != want:
    bad.append("[Context] is %s, not %s" % (got, want))
for section in c.sections():
    if section.endswith("Bus Policy"):
        bad.append("talks to a bus name (%s)" % section)
# The two environment variables of the manifest, and no other: GIO is told there is no proxy to ask the portal for (RFC-074 PR 2, G1);
# WebKit is told to start its web process in a sandbox of its own, which the accessible tree needs (RFC-074 §21.2.1, G5).
# The requirement of Flatpak 1.16.0, as flatpak-builder wrote it into the metadata (RFC-074 §24.3): what makes Flatpak refuse an installation
# where its portal cannot grant the web process its accessibility name (1.14: "needs a later flatpak version").
if values("Application").get("required-flatpak") != ["1.16.0"]:
    bad.append("[Application] required-flatpak is %s, not 1.16.0" % values("Application").get("required-flatpak"))
if values("Environment") != {"GIO_USE_PROXY_RESOLVER": ["dummy"], "WEBKIT_FORCE_SANDBOX": ["1"]}:
    bad.append("[Environment] is %s, not GIO_USE_PROXY_RESOLVER=dummy and WEBKIT_FORCE_SANDBOX=1" % values("Environment"))
if bad:
    print("check-flatpak: FAIL the build: " + "; ".join(bad), file=sys.stderr)
    sys.exit(1)
print("check-flatpak: the build's [Context] is the four permissions and nothing else, it talks to no bus name, and it requires Flatpak 1.16.0")
PY
}

# The Exec line of a desktop file that Flatpak will install: `omriss %f`, and no forwarding marker of its own.
check_exec() { # DESKTOP_FILE
  grep -qx 'Exec=omriss %f' "$1" && ! grep -q '@@' "$1"
}

# The generator's packages come from a file in which every one is pinned to hashes (RFC-074 §16); the script that
# installs them says --require-hashes.
check_hashes() { # REQUIREMENTS SCRIPT
  grep -q -- '--require-hashes' "$2" || { echo "check-flatpak: $2 does not install with --require-hashes" >&2; return 1; }
  python3 -I - "$1" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\\\n", " ")
pinned = 0
for line in text.splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    if not re.match(r"^[A-Za-z0-9_.\-]+==[A-Za-z0-9_.!+]+(\s+--hash=sha256:[0-9a-f]{64})+$", line):
        print("check-flatpak: FAIL a requirement without a hash, or not an exact version: " + line[:80], file=sys.stderr)
        sys.exit(1)
    pinned += 1
if pinned < 3:
    print("check-flatpak: FAIL the generator's requirements are almost empty", file=sys.stderr)
    sys.exit(1)
print("check-flatpak: the generator's %d packages are each pinned by hash" % pinned)
PY
}

# The generator is downloaded with a retry (RFC-074 §26), over https only, and what arrives is still checked against the pinned
# SHA-256 before it is run: the retry must not be what removes that check.
check_retry() { # SCRIPT
  python3 -I - "$1" <<'PY'
import re, shlex, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\\\n", " ")
lines = [l for l in text.splitlines() if not l.lstrip().startswith("#")]
calls = [l for l in lines if re.match(r"\s*curl\s", l)]
gen = [l for l in calls if "flatpak-cargo-generator.py" in l]
def bad(msg):
    print("check-flatpak: FAIL " + msg, file=sys.stderr); sys.exit(1)
if len(gen) != 1 or len(calls) != 1:
    bad("the script does not download the generator with exactly one curl (%d curl calls, %d for the generator)" % (len(calls), len(gen)))
words = shlex.split(gen[0])
def opt(name, value):
    return any(words[i] == name and words[i + 1] == value for i in range(len(words) - 1))
for name, value in (("--proto", "=https"), ("--retry", "5"), ("--retry-delay", "10")):
    if not opt(name, value):
        bad("the generator's curl has no %s %s" % (name, value))
if "--retry-all-errors" not in words:
    bad("the generator's curl has no --retry-all-errors")
if not any(re.fullmatch(r"-[A-Za-z]*f[A-Za-z]*", w) or w == "--fail" for w in words):
    bad("the generator's curl does not fail on an HTTP error (-f)")
rest = lines[lines.index(gen[0]) + 1:]
if not any(re.search(r"sha256sum\s+--check", l) and "exit 1" in l for l in rest):
    bad("the generator is not checked against the pinned SHA-256 after its download (and refused when it differs)")
print("check-flatpak: the generator's download is retried, over https, and still checked against the pinned SHA-256")
PY
}

if [ "$selftest" = 1 ]; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  expect() { # fail|pass NAME COMMAND...
    local want=$1 name=$2; shift 2
    if "$@" >/dev/null 2>&1; then got=pass; else got=fail; fi
    [ "$got" = "$want" ] && say "self-test ok: $name ($got)" || bad "self-test: $name should $want and it did $got"
  }
  manifest_with() { printf 'app-id: x\nfinish-args:\n  - --socket=wayland        # a reason\n  - --socket=fallback-x11\n  - --share=ipc\n  - --device=dri\n  - --env=GIO_USE_PROXY_RESOLVER=dummy\n  - --env=WEBKIT_FORCE_SANDBOX=1\n  - --require-version=1.16.0\n%s\nmodules: []\n' "$1" > "$t/m.yaml"; }
  manifest_with ''; expect pass "the four permissions and the two variables as written" check_permissions "$t/m.yaml"
  manifest_with '  - --env=LD_PRELOAD=/x.so'; expect fail "another environment variable" check_permissions "$t/m.yaml"
  manifest_with ''; sed 's/^  - --require-version=1.16.0$//' "$t/m.yaml" > "$t/m3.yaml"
  expect fail "the Flatpak requirement missing" check_permissions "$t/m3.yaml"
  sed 's/--require-version=1.16.0/--require-version=1.14.0/' "$t/m.yaml" > "$t/m3.yaml"; expect fail "the requirement lowered to 1.14.0" check_permissions "$t/m3.yaml"
  sed 's/--require-version=1.16.0/--require-version=1.16.6/' "$t/m.yaml" > "$t/m3.yaml"; expect fail "the requirement raised to 1.16.6 (it follows the feature, not the fixes)" check_permissions "$t/m3.yaml"
  sed 's/^  - --require-version=1.16.0$/&\n  - --require-version=1.14.0/' "$t/m.yaml" > "$t/m3.yaml"; expect fail "the requirement twice, once lower" check_permissions "$t/m3.yaml"
  sed 's/^  - --env=WEBKIT_FORCE_SANDBOX=1$//' "$t/m.yaml" > "$t/m2.yaml"; expect fail "the WebKit variable missing" check_permissions "$t/m2.yaml"
  manifest_with '  - --env=WEBKIT_FORCE_SANDBOX=0'; expect fail "the WebKit variable twice, once off" check_permissions "$t/m.yaml"
  manifest_with "  - '--socket=session-bus'"; expect fail "a quoted socket=session-bus" check_permissions "$t/m.yaml"
  manifest_with '  - "--device=all"'; expect fail "a quoted device=all" check_permissions "$t/m.yaml"
  manifest_with '  - --socket=pulseaudio'; expect fail "socket=pulseaudio" check_permissions "$t/m.yaml"
  manifest_with '  - --share=network'; expect fail "share=network" check_permissions "$t/m.yaml"
  manifest_with '  - --talk-name=org.freedesktop.Notifications'; expect fail "a talk-name" check_permissions "$t/m.yaml"
  meta() { printf '[Application]\nname=x\nrequired-flatpak=1.16.0\n\n[Context]\nshared=ipc;\nsockets=fallback-x11;wayland;\ndevices=dri;\n\n[Environment]\nGIO_USE_PROXY_RESOLVER=dummy\nWEBKIT_FORCE_SANDBOX=1\n%s\n' "$1" > "$t/metadata"; }
  meta ''; expect pass "the metadata of the four" check_metadata "$t/metadata"
  meta 'filesystems=home;'; expect fail "filesystems=home" check_metadata "$t/metadata"
  meta 'persistent=.x;'; expect fail "a persistent folder" check_metadata "$t/metadata"
  sed -i 's/^shared=ipc;/shared=ipc;network;/' "$t/metadata"; expect fail "shared network" check_metadata "$t/metadata"
  meta ''; sed -i 's/^sockets=.*/sockets=fallback-x11;wayland;session-bus;/' "$t/metadata"; expect fail "socket session-bus" check_metadata "$t/metadata"
  meta ''; sed -i 's/^devices=.*/devices=all;/' "$t/metadata"; expect fail "device all" check_metadata "$t/metadata"
  meta ''; sed -i 's/^sockets=.*/sockets=fallback-x11;wayland;pulseaudio;/' "$t/metadata"; expect fail "socket pulseaudio" check_metadata "$t/metadata"
  meta ''; printf '\n[Session Bus Policy]\norg.freedesktop.Notifications=talk\n' >> "$t/metadata"; expect fail "a session bus name" check_metadata "$t/metadata"
  meta ''; sed -i '/^devices=/d' "$t/metadata"; expect fail "a permission missing" check_metadata "$t/metadata"
  meta 'LD_PRELOAD=/x.so'; expect fail "another environment variable" check_metadata "$t/metadata"
  meta ''; sed -i '/^GIO_USE/d' "$t/metadata"; expect fail "the environment variable missing" check_metadata "$t/metadata"
  meta ''; sed -i '/^WEBKIT_FORCE_SANDBOX/d' "$t/metadata"; expect fail "the WebKit variable missing" check_metadata "$t/metadata"
  meta ''; sed -i 's/^WEBKIT_FORCE_SANDBOX=1/WEBKIT_FORCE_SANDBOX=0/' "$t/metadata"; expect fail "the WebKit variable off" check_metadata "$t/metadata"
  meta ''; sed -i '/^required-flatpak=/d' "$t/metadata"; expect fail "the built metadata without required-flatpak" check_metadata "$t/metadata"
  meta ''; sed -i 's/^required-flatpak=.*/required-flatpak=1.14.0/' "$t/metadata"; expect fail "required-flatpak=1.14.0 in the built metadata" check_metadata "$t/metadata"
  meta ''; sed -i 's/^required-flatpak=.*/required-flatpak=1.16.6/' "$t/metadata"; expect fail "required-flatpak=1.16.6 in the built metadata" check_metadata "$t/metadata"
  meta ''; sed -i 's/^sockets=.*/sockets=fallback-x11;wayland;x11;/' "$t/metadata"; expect pass "x11 beside fallback-x11 (older builders write it)" check_metadata "$t/metadata"
  meta ''; sed -i 's/^sockets=.*/sockets=wayland;x11;/' "$t/metadata"; expect fail "x11 in place of fallback-x11" check_metadata "$t/metadata"
  printf '[Desktop Entry]\nExec=omriss %%f\n' > "$t/d.desktop"; expect pass "Exec=omriss %f" check_exec "$t/d.desktop"
  printf '[Desktop Entry]\nExec=omriss @@ %%f @@\n' > "$t/d.desktop"; expect fail "Exec=omriss @@ %f @@ (refused at install)" check_exec "$t/d.desktop"
  printf '[Desktop Entry]\nExec=omriss @@u %%u @@\n' > "$t/d.desktop"; expect fail "Exec=omriss @@u %u @@" check_exec "$t/d.desktop"
  printf '[Desktop Entry]\nExec=omriss %%u\n' > "$t/d.desktop"; expect fail "Exec=omriss %u (URIs)" check_exec "$t/d.desktop"
  h=$(printf 'a%.0s' $(seq 64))
  printf '# c\nfoo==1.0 \\\n    --hash=sha256:%s\nbar==2 \\\n    --hash=sha256:%s \\\n    --hash=sha256:%s\nbaz==3 --hash=sha256:%s\n' "$h" "$h" "$h" "$h" > "$t/req.txt"
  printf 'pip install --require-hashes -r x\n' > "$t/ok.sh"; printf 'pip install -r x\n' > "$t/no.sh"
  expect pass "hashed requirements" check_hashes "$t/req.txt" "$t/ok.sh"
  expect fail "an installer without --require-hashes" check_hashes "$t/req.txt" "$t/no.sh"
  printf 'qux==1.0\n' >> "$t/req.txt"; expect fail "a package without a hash" check_hashes "$t/req.txt" "$t/ok.sh"
  printf 'foo==1.0 \\\n    --hash=sha256:%s\nbar==2 --hash=sha256:%s\nbaz>=3 --hash=sha256:%s\n' "$h" "$h" "$h" > "$t/req.txt"; expect fail "a range, not a version" check_hashes "$t/req.txt" "$t/ok.sh"
  good='curl --proto '"'"'=https'"'"' --retry 5 --retry-all-errors --retry-delay 10 -fsSL -o "$w/g.py" \\\n  "https://x/flatpak-cargo-generator.py"\necho "$sha  $w/g.py" | sha256sum --check --status \\\n  || { echo bad >&2; exit 1; }\n'
  retry_script() { printf "$good" | sed "$1" > "$t/rs.sh"; }
  retry_script 's/^$//'; expect pass "the generator's download retried, over https, and checked" check_retry "$t/rs.sh"
  retry_script "s/ --retry 5//"; expect fail "the retry count removed" check_retry "$t/rs.sh"
  retry_script "s/--retry 5/--retry 1/"; expect fail "the retry count lowered to 1" check_retry "$t/rs.sh"
  retry_script "s/ --retry-all-errors//"; expect fail "--retry-all-errors removed" check_retry "$t/rs.sh"
  retry_script "s/ --retry-delay 10//"; expect fail "the retry delay removed" check_retry "$t/rs.sh"
  retry_script "s/ --proto '=https'//"; expect fail "--proto =https removed" check_retry "$t/rs.sh"
  retry_script "s/-fsSL/-sSL/"; expect fail "-f removed (an error page would be taken as the file)" check_retry "$t/rs.sh"
  retry_script "s/sha256sum --check --status/true/"; expect fail "the checksum check removed" check_retry "$t/rs.sh"
  retry_script "s/exit 1/true/"; expect fail "the checksum's refusal removed" check_retry "$t/rs.sh"
  retry_script 's/^curl /# curl /'; expect fail "the curl commented out" check_retry "$t/rs.sh"
  retry_script 's/$/\ncurl -fsSL https:\/\/y\/flatpak-cargo-generator.py/'; expect fail "a second, bare curl" check_retry "$t/rs.sh"
  expect pass "the real script" check_retry scripts/flatpak-sources.sh
  [ "$fail" = 0 ] && say "self-test ok" || exit 1
  exit 0
fi

desktop-file-validate "$desktop" && say "the desktop file is valid" || bad "desktop-file-validate"
lint manifest "$manifest" && say "the manifest passes flatpak-builder-lint" || bad "flatpak-builder-lint manifest"
lint appstream "$metainfo" >/dev/null && say "the MetaInfo passes flatpak-builder-lint" || bad "flatpak-builder-lint appstream"

check_permissions "$manifest" && say "the permissions are the four of RFC-074 §5.3, the two environment variables, and the requirement of Flatpak 1.16.0" || bad "finish-args are '$(permissions_of "$manifest" | tr '\n' ' ')', not '$want_permissions'"
check_hashes scripts/flatpak-generator-requirements.txt scripts/flatpak-sources.sh || fail=1
check_retry scripts/flatpak-sources.sh || fail=1

if [ -n "$build" ]; then
  files="$build/files"
  # G3 (RFC-074 §16): the desktop file says `Exec=omriss %f` and nothing else. At install Flatpak makes of it
  # `flatpak run ... --file-forwarding io.github.nabbisen.omriss @@ %f @@` (paths; `%u` would give `@@u` and URIs); a
  # `@@` written here is refused by the install ("Invalid Exec argument @@"), which is why none is allowed.
  for d in "$files" "$build/export"; do
    check_exec "$d/share/applications/io.github.nabbisen.omriss.desktop" \
      && say "the desktop file in ${d#"$build"/} has Exec=omriss %f, which Flatpak makes forward files as paths (G3)" \
      || bad "the Exec line of ${d#"$build"/}/share/applications is not 'Exec=omriss %f', or has a @@ the install refuses"
  done
  [ -e "$files/lib/libxdo.so.3" ] && say "libxdo is in /app/lib (G4)" || bad "no /app/lib/libxdo.so.3"
  [ -x "$files/bin/omriss" ] && say "the binary is in /app/bin" || bad "no /app/bin/omriss"
  for f in share/licenses/io.github.nabbisen.omriss/LICENSE share/icons/hicolor/256x256/apps/io.github.nabbisen.omriss.png \
           share/metainfo/io.github.nabbisen.omriss.metainfo.xml; do
    [ -e "$files/$f" ] || bad "/app/$f is not installed"
  done
  # The permissions as the build recorded them: exactly the four (RFC-074 §16).
  check_metadata "$build/metadata" || fail=1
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
