#!/usr/bin/env bash
# Tests for scripts/release-facts.sh and `changelog-section.sh --unreleased` (0.18.0 B.9): a dry run
# rehearses everything except the two facts that belong to the release day, and a real run keeps
# both strict. No network.
#
#   scripts/test-release-facts.sh
set -uo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fails=0
ok()   { echo "ok    $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }

# expect LABEL pass|fail ENV... -- COMMAND...   (the command runs with the env, output discarded)
expect() {
  local label=$1 want=$2; shift 2
  local envs=()
  while [ "$1" != -- ]; do envs+=("$1"); shift; done
  shift
  if env "${envs[@]}" "$@" >"$tmp/out" 2>&1; then got=pass; else got=fail; fi
  if [ "$got" = "$want" ]; then ok "$label"; else fail "$label (wanted $want, got $got)"; cat "$tmp/out"; fi
}

# The CHANGELOGs a release can be in.
cat > "$tmp/before-tag.md" <<'MD'
# Changelog

## [Unreleased]

### Fixed

- Something users will read.

## [0.17.0] - 2026-11-03

### Added

- Old.
MD
cat > "$tmp/after-tag.md" <<'MD'
# Changelog

## [Unreleased]

## [0.18.0] - 2026-12-01

### Fixed

- Something users will read.

## [0.17.0] - 2026-11-03

- Old.
MD
cat > "$tmp/empty-unreleased.md" <<'MD'
# Changelog

## [Unreleased]

## [0.17.0] - 2026-11-03

- Old.
MD
printf '<component><releases>\n<release version="0.17.0" date="2026-11-03"/>\n</releases></component>\n' > "$tmp/metainfo-before.xml"
printf '<component><releases>\n<release version="0.18.0" date="2026-12-01"/>\n<release version="0.17.0" date="2026-11-03"/>\n</releases></component>\n' > "$tmp/metainfo-after.xml"

F=scripts/release-facts.sh
echo "-- the CHANGELOG"
expect "real run, before the tag: refused (no dated section)" fail CHANGELOG_FILE=$tmp/before-tag.md -- bash $F changelog 0.18.0
expect "real run, after the tag commit: passes" pass CHANGELOG_FILE=$tmp/after-tag.md -- bash $F changelog 0.18.0
expect "real run, an empty dated section: refused" fail CHANGELOG_FILE=$tmp/empty-unreleased.md -- bash $F changelog 0.18.0
expect "real run asks for ITS version, not another" fail CHANGELOG_FILE=$tmp/after-tag.md -- bash $F changelog 0.19.0
expect "dry run, before the tag: passes ([Unreleased] has notes)" pass CHANGELOG_FILE=$tmp/before-tag.md RELEASE_DRY_RUN=true -- bash $F changelog 0.18.0
expect "dry run, [Unreleased] empty: refused (nothing to release)" fail CHANGELOG_FILE=$tmp/empty-unreleased.md RELEASE_DRY_RUN=true -- bash $F changelog 0.18.0
expect "a dry run input that is not 'true' is a real run" fail CHANGELOG_FILE=$tmp/before-tag.md RELEASE_DRY_RUN=false -- bash $F changelog 0.18.0
expect "a dry run input that is empty (a pushed tag) is a real run" fail CHANGELOG_FILE=$tmp/before-tag.md RELEASE_DRY_RUN= -- bash $F changelog 0.18.0

echo "-- the section the notes are made from"
body=$(CHANGELOG_FILE=$tmp/before-tag.md bash scripts/changelog-section.sh --unreleased)
if [ "$body" = "$(printf '### Fixed\n\n- Something users will read.')" ]; then ok "--unreleased prints the body and stops at the next heading"; else fail "--unreleased body: $body"; fi
body=$(CHANGELOG_FILE=$tmp/after-tag.md bash scripts/changelog-section.sh 0.18.0)
if [ "$body" = "$(printf '### Fixed\n\n- Something users will read.')" ]; then ok "a dated section prints as before"; else fail "dated body: $body"; fi

echo "-- the metainfo"
expect "real run, before the tag: refused (no <release>)" fail METAINFO_FILE=$tmp/metainfo-before.xml -- bash $F metainfo 0.18.0
expect "real run, after the tag commit: passes" pass METAINFO_FILE=$tmp/metainfo-after.xml -- bash $F metainfo 0.18.0
expect "real run, an entry for another version only: refused" fail METAINFO_FILE=$tmp/metainfo-after.xml -- bash $F metainfo 0.19.0
expect "dry run, before the tag: passes, with a notice" pass METAINFO_FILE=$tmp/metainfo-before.xml RELEASE_DRY_RUN=true -- bash $F metainfo 0.18.0
RELEASE_DRY_RUN=true METAINFO_FILE=$tmp/metainfo-before.xml bash $F metainfo 0.18.0 2>&1 | grep -q '^::notice::dry run' \
  && ok "the dry run says what it skipped" || fail "the dry run says nothing"
expect "dry run, with the entry: passes" pass METAINFO_FILE=$tmp/metainfo-after.xml RELEASE_DRY_RUN=true -- bash $F metainfo 0.18.0

echo "-- the licence files in a package (RFC-089 §9.1)"
std_notices="$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html"
packed() { rm -rf "$tmp/pkg"; mkdir "$tmp/pkg"; cp LICENSE THIRD-PARTY-LICENSES.md "$std_notices" "$tmp/pkg/"; }
packed; expect "a folder with the three files passes" pass X=x -- bash $F package "$tmp/pkg"
packed; rm "$tmp/pkg/LICENSE"; expect "without LICENSE: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; rm "$tmp/pkg/THIRD-PARTY-LICENSES.md"; expect "without THIRD-PARTY-LICENSES.md: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; : > "$tmp/pkg/THIRD-PARTY-LICENSES.md"; expect "an empty one: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; echo more >> "$tmp/pkg/LICENSE"; expect "a LICENSE that is not the repository's: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; rm "$tmp/pkg/COPYRIGHT-library.html"; expect "without COPYRIGHT-library.html: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; : > "$tmp/pkg/COPYRIGHT-library.html"; expect "an empty COPYRIGHT-library.html: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; echo more >> "$tmp/pkg/COPYRIGHT-library.html"; expect "a COPYRIGHT-library.html that is not this toolchain's: refused" fail X=x -- bash $F package "$tmp/pkg"
packed; expect "a toolchain without the file: refused, not passed over" fail STD_NOTICES_FILE=$tmp/none.html -- bash $F package "$tmp/pkg"
packed; expect "a dry run is just as strict" fail RELEASE_DRY_RUN=true -- bash $F package "$tmp"
packed; (cd "$tmp" && bash "$OLDPWD/$F" package pkg) >/dev/null 2>&1 && ok "a folder named from where the caller stands" || fail "a relative folder is not found"

echo "-- the toolchain a build job has is the one the standard library's notices were checked with (RFC-089 §9.6)"
here=$(rustc --version)
printf '#!/bin/sh\nprintf "%%s\\r\\n" "$FAKE_RUSTC"\n' > "$tmp/fake-rustc"; chmod +x "$tmp/fake-rustc"
expect "the same toolchain passes" pass -- bash $F toolchain "$here"
expect "another toolchain: refused" fail -- bash $F toolchain "rustc 0.0.1 (aaaaaaaaa 2000-01-01)"
expect "a dry run is just as strict" fail RELEASE_DRY_RUN=true -- bash $F toolchain "rustc 0.0.1 (aaaaaaaaa 2000-01-01)"
expect "the same version at another commit: refused" fail RUSTC="$tmp/fake-rustc" FAKE_RUSTC="rustc 1.100.1 (bbbbbbbbb 2026-11-25)" -- bash $F toolchain "rustc 1.100.1 (aaaaaaaaa 2026-11-25)"
expect "a line ending in CR LF (Windows) still matches" pass RUSTC="$tmp/fake-rustc" FAKE_RUSTC="rustc 1.100.1 (aaaaaaaaa 2026-11-25)" -- bash $F toolchain "rustc 1.100.1 (aaaaaaaaa 2026-11-25)"
expect "nothing said by verify: refused, not passed over" fail -- bash $F toolchain ""
expect "no argument: refused" fail -- bash $F toolchain
expect "nothing said by verify, and a rustc that says nothing: still refused" fail RUSTC="$tmp/fake-rustc" FAKE_RUSTC="" -- bash $F toolchain ""
said=$(bash $F toolchain "rustc 0.0.1 (aaaaaaaaa 2000-01-01)" 2>&1); [[ "$said" == *"stable moved"* && "$said" == *"rustc 0.0.1"* ]] && ok "the failure says what happened" || fail "the failure does not say what happened"

echo "-- release.yml: verify checks and says, both build jobs compare (RFC-089 §9.6), and the Windows checks gate the release (RFC-090 §11)"
WORKFLOW=${WORKFLOW:-.github/workflows/release.yml}
python3 -I - "$WORKFLOW" <<'WIRING'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
jobs = {m.group(1): m.group(2) for m in re.finditer(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", text.split("\njobs:\n", 1)[1], re.M | re.S)}
problems = []
def has(job, pattern, what):
    if not re.search(pattern, jobs.get(job, ""), re.M):
        problems.append(f"{job}: {what}")
def before(job, first, second, what):
    body = jobs.get(job, "")
    a, b = body.find(first), body.find(second)
    if a < 0 or b < 0 or a > b:
        problems.append(f"{job}: {what}")
has("verify", r"^      rustc: \$\{\{ steps\.std\.outputs\.rustc \}\}$", "does not publish the toolchain as an output")
has("verify", r"--component rust-src", "does not install rust-src")
has("verify", r"^        id: std$", "the guard's step has no id")
has("verify", r"^          bash scripts/check-std-notices\.sh$", "does not run the guard")
has("verify", r"^          bash scripts/check-std-notices\.sh --self-test$", "does not run the guard's self-test")
has("verify", r'echo "rustc=\$\(rustc --version[^\n]*>> "\$GITHUB_OUTPUT"', "does not write rustc --version to its output")
before("verify", "check-std-notices.sh --self-test", "check-std-notices.sh\n", "runs the guard before its self-test")
for job in ("package", "linux"):
    has(job, r"^          VERIFIED_RUSTC: \$\{\{ needs\.verify\.outputs\.rustc \}\}$", "does not take the toolchain from verify")
    has(job, r'bash scripts/release-facts\.sh toolchain "\$VERIFIED_RUSTC"$', "does not compare its toolchain with it")
    before(job, "release-facts.sh toolchain", "Test before packaging", "compares only after it has tested")
    before(job, "rustup toolchain install stable", "release-facts.sh toolchain", "compares before it installs the toolchain")
# RFC-090 §11: the Windows checks gate the release, in the file that ships.
has("package", r"^          name: omriss-windows-exe$", "does not keep the binary for the Windows checks")
has("package", r"^          path: target/release/omriss\.exe$", "keeps another file than the one it stages")
has("windows-checks", r"^    needs: \[verify, package\]$", "does not wait for the binary")
has("windows-checks", r"^    uses: \./\.github/workflows/windows-checks\.yml$", "does not call the Windows checks")
has("windows-checks", r"^      exe-artifact: omriss-windows-exe$", "does not check the binary that package built")
has("release", r"^    needs: \[[^\]]*windows-checks[^\]]*\]$", "does not wait for the Windows checks")
checks = open(".github/workflows/windows-checks.yml", encoding="utf-8").read().replace("\r\n", "\n")
for item in ("typing", "large", "japanese", "language", "reduced", "dialog", "measure"):
    if not re.search(r"checks\.ps1 -Exe \$env:EXE -Out out/\w+ -Items " + item + r"\b", checks):
        problems.append("windows-checks.yml does not run the item " + item)
for what, pattern in (("workflow_call", r"^  workflow_call:$"), ("workflow_dispatch", r"^  workflow_dispatch:$"),
                      ("the Japanese input method's installation", r"install-japanese\.ps1"),
                      ("the upload of the evidence", r"name: windows-checks$")):
    if not re.search(pattern, checks, re.M):
        problems.append("windows-checks.yml has no " + what)
if len(re.findall(r"^        if: \$\{\{ !cancelled\(\) \}\}$", checks, re.M)) < 7:
    problems.append("windows-checks.yml: an item stops the ones after it")
print("\n".join(problems))
sys.exit(1 if problems else 0)
WIRING
[ $? -eq 0 ] && ok "release.yml: verify and both build jobs are wired" || fail "release.yml is not wired (above)"

echo "-- the packaging uses it"
grep -q 'release-facts.sh package "$stage/unpacked/$name"' scripts/build-linux-tarball.sh && ok "build-linux-tarball.sh checks the tarball it made" || fail "the tarball is not checked"
grep -q 'release-facts.sh package staging' .github/workflows/release.yml && ok "the MSIX staging folder is checked before packing" || fail "the MSIX staging folder is not checked"
grep -q 'Copy-Item LICENSE, THIRD-PARTY-LICENSES.md staging/' .github/workflows/release.yml && ok "the MSIX stage copies both files" || fail "the MSIX stage does not copy both"
grep -q "Copy-Item (Join-Path \$sysroot 'share/doc/rust/COPYRIGHT-library.html') staging/" .github/workflows/release.yml && ok "the MSIX stage copies the toolchain's COPYRIGHT-library.html" || fail "the MSIX stage does not copy COPYRIGHT-library.html"
grep -q 'install -m644 LICENSE THIRD-PARTY-LICENSES.md "$std_notices"' scripts/build-linux-tarball.sh && ok "the tarball gets the toolchain's COPYRIGHT-library.html" || fail "the tarball does not get COPYRIGHT-library.html"

echo "-- the tarball script uses it, and the workflow passes the input"
grep -q 'scripts/release-facts.sh metainfo' scripts/build-linux-tarball.sh && ok "build-linux-tarball.sh checks the metainfo through release-facts.sh" || fail "build-linux-tarball.sh has its own check"
grep -q 'release-facts.sh changelog' .github/workflows/release.yml && ok "verify checks the CHANGELOG through release-facts.sh" || fail "verify has its own check"
[ "$(grep -c 'RELEASE_DRY_RUN: \${{ github.event.inputs.dry_run }}' .github/workflows/release.yml)" = 2 ] && ok "verify and the Linux job both pass the dry-run input" || fail "RELEASE_DRY_RUN is not passed to both jobs"

[ "$fails" -eq 0 ] && { echo "all release-facts tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }
