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

echo "-- a dry run of a tag that exists (RFC-091 PR 3)"
# A repository of its own: a commit with the tag 0.18.1 on it, and another commit after it.
g=$tmp/g.git
git init -q --bare "$g"
tree=$(GIT_DIR=$g git hash-object -t tree -w /dev/null)
c1=$(GIT_DIR=$g GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid git commit-tree "$tree" -m released)
c2=$(GIT_DIR=$g GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid git commit-tree "$tree" -p "$c1" -m later)
GIT_DIR=$g git update-ref refs/tags/0.18.1 "$c1"
GIT_DIR=$g git update-ref refs/heads/main "$c2"
cat > "$tmp/released.md" <<'MD'
# Changelog

## [Unreleased]

## [0.18.1] - 2026-12-07

### Fixed

- Something users will read.

## [0.17.0] - 2026-11-03

- Old.
MD
printf '<component><releases>\n<release version="0.18.1" date="2026-12-07"/>\n</releases></component>\n' > "$tmp/metainfo-released.xml"
printf '<component><releases>\n<release version="0.17.0" date="2026-11-03"/>\n</releases></component>\n' > "$tmp/metainfo-not-released.xml"
GIT_DIR=$g git symbolic-ref HEAD refs/heads/atag; GIT_DIR=$g git update-ref refs/heads/atag "$c1"
D="GIT_DIR=$g RELEASE_DRY_RUN=true"
expect "dry run of the released tag, [Unreleased] empty: passes on the dated section" pass $D RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
expect "dry run of the released tag, the dated section missing: refused, as a real run does" fail $D RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/empty-unreleased.md -- bash $F changelog 0.18.1
expect "dry run of the released tag, [Unreleased] full but no dated section: still refused" fail $D RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/before-tag.md -- bash $F changelog 0.18.1
expect "dry run of a branch, [Unreleased] empty: still refused" fail $D RELEASE_REF=main CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
expect "dry run of a branch, [Unreleased] with notes: still passes" pass $D RELEASE_REF=main CHANGELOG_FILE=$tmp/before-tag.md -- bash $F changelog 0.18.0
expect "dry run with no ref (as before), [Unreleased] empty: refused" fail $D CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
expect "dry run naming a tag that does not exist, [Unreleased] empty: refused" fail $D RELEASE_REF=0.19.0 CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.19.0
expect "dry run naming a branch that looks like a version: refused as a branch" fail $D RELEASE_REF=0.18.2 CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
GIT_DIR=$g git update-ref refs/heads/atag "$c2"
expect "the tree is not the tag's commit: the tag is not what is being checked, so as a branch" fail $D RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
GIT_DIR=$g git update-ref refs/heads/atag "$c1"
expect "a real run is unchanged by RELEASE_REF: passes on the dated section" pass GIT_DIR=$g RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/released.md -- bash $F changelog 0.18.1
expect "a real run is unchanged by RELEASE_REF: refused without it" fail GIT_DIR=$g RELEASE_REF=0.18.1 CHANGELOG_FILE=$tmp/before-tag.md -- bash $F changelog 0.18.1
expect "dry run of the released tag, its metainfo entry present: passes" pass $D RELEASE_REF=0.18.1 METAINFO_FILE=$tmp/metainfo-released.xml -- bash $F metainfo 0.18.1
expect "dry run of the released tag, its metainfo entry missing: refused" fail $D RELEASE_REF=0.18.1 METAINFO_FILE=$tmp/metainfo-not-released.xml -- bash $F metainfo 0.18.1
expect "dry run of a branch, its metainfo entry missing: still only a notice" pass $D RELEASE_REF=main METAINFO_FILE=$tmp/metainfo-not-released.xml -- bash $F metainfo 0.18.1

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

echo "-- the screenshots are pinned to the release (RFC-074 §20.1.2)"
# A repository with the files in docs/assets, a commit tagged 0.19.0 and a later one.
p=$tmp/pin
git init -q "$p"
mkdir -p "$p/docs/assets/sub"; printf x > "$p/docs/assets/screenshot-01.png"; printf y > "$p/docs/assets/screenshot-02.png"; printf z > "$p/docs/assets/sub/shot.png"
GIT_DIR=$p/.git GIT_WORK_TREE=$p git add docs
GIT_DIR=$p/.git GIT_WORK_TREE=$p GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid git commit -q -m tagged
GIT_DIR=$p/.git git update-ref refs/tags/0.19.0 HEAD
P="GIT_DIR=$p/.git"
U=https://raw.githubusercontent.com/nabbisen/omriss
img() { printf '<component><screenshots>\n'; for u in "$@"; do printf '<screenshot><image>%s</image></screenshot>\n' "$u"; done; printf '</screenshots></component>\n'; }
img $U/0.19.0/docs/assets/screenshot-01.png $U/0.19.0/docs/assets/screenshot-02.png > "$tmp/pin-ok.xml"
img $U/main/docs/assets/screenshot-01.png $U/0.19.0/docs/assets/screenshot-02.png > "$tmp/pin-one-main.xml"
img $U/0.18.1/docs/assets/screenshot-01.png > "$tmp/pin-other-tag.xml"
img $U/0.19.0/docs/assets/screenshot-09.png > "$tmp/pin-missing.xml"
img $U/0.19.0/docs/assets/sub/shot.png > "$tmp/pin-sub.xml"
img $U/0.19.0/docs/assets/../screenshot-01.png > "$tmp/pin-dots.xml"
img "$U/0.19.0/docs/assets/screenshot-01.png?raw=1" > "$tmp/pin-query.xml"
img https://example.invalid/0.19.0/docs/assets/screenshot-01.png > "$tmp/pin-elsewhere.xml"
printf '<component><screenshots></screenshots></component>\n' > "$tmp/pin-none.xml"
expect "real run, every image pinned and in the tree: passes" pass $P METAINFO_FILE=$tmp/pin-ok.xml -- bash $F pin 0.19.0
expect "real run, one image still on main: refused" fail $P METAINFO_FILE=$tmp/pin-one-main.xml -- bash $F pin 0.19.0
expect "real run, an image of another release: refused" fail $P METAINFO_FILE=$tmp/pin-other-tag.xml -- bash $F pin 0.19.0
expect "real run, a pinned image whose file is not in the tree: refused" fail $P METAINFO_FILE=$tmp/pin-missing.xml -- bash $F pin 0.19.0
expect "real run, a file in a subfolder of docs/assets (it exists, but the listing's are flat files): refused" fail $P METAINFO_FILE=$tmp/pin-sub.xml -- bash $F pin 0.19.0
expect "real run, a path that leaves docs/assets: refused" fail $P METAINFO_FILE=$tmp/pin-dots.xml -- bash $F pin 0.19.0
expect "real run, a query on the file name: refused" fail $P METAINFO_FILE=$tmp/pin-query.xml -- bash $F pin 0.19.0
expect "real run, another host: refused" fail $P METAINFO_FILE=$tmp/pin-elsewhere.xml -- bash $F pin 0.19.0
expect "real run, no image at all: refused" fail $P METAINFO_FILE=$tmp/pin-none.xml -- bash $F pin 0.19.0
expect "real run asks for ITS version, not another" fail $P METAINFO_FILE=$tmp/pin-ok.xml -- bash $F pin 0.20.0
expect "dry run of a branch, an image on main: passes, as a notice" pass $P RELEASE_DRY_RUN=true RELEASE_REF=main METAINFO_FILE=$tmp/pin-one-main.xml -- bash $F pin 0.19.0
RELEASE_DRY_RUN=true RELEASE_REF=main GIT_DIR=$p/.git METAINFO_FILE=$tmp/pin-one-main.xml bash $F pin 0.19.0 2>&1 | grep -q '^::notice::dry run: .*/main/docs/assets/screenshot-01.png' \
  && ok "the dry run names the image that is not pinned yet" || fail "the dry run does not say which image"
expect "dry run of the released tag, an image on main: refused, as a real run does" fail $P RELEASE_DRY_RUN=true RELEASE_REF=0.19.0 METAINFO_FILE=$tmp/pin-one-main.xml -- bash $F pin 0.19.0
expect "dry run of the released tag, pinned: passes" pass $P RELEASE_DRY_RUN=true RELEASE_REF=0.19.0 METAINFO_FILE=$tmp/pin-ok.xml -- bash $F pin 0.19.0
printf '<component><screenshots>\r\n<screenshot><image>%s</image></screenshot>\r\n</screenshots></component>\r\n' "$U/0.19.0/docs/assets/screenshot-01.png" > "$tmp/pin-crlf.xml"
expect "a MetaInfo with CRLF line ends: still passes" pass $P METAINFO_FILE=$tmp/pin-crlf.xml -- bash $F pin 0.19.0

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
for job in ("verify", "linux"):
    has(job, r"^          RELEASE_REF: \$\{\{ github\.event\.inputs\.tag \|\| github\.ref_name \}\}$", "does not tell the facts which ref it was asked about")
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

echo "-- the tarball script uses it, and the workflow says whether it is a dry run"
grep -q 'scripts/release-facts.sh metainfo' scripts/build-linux-tarball.sh && ok "build-linux-tarball.sh checks the metainfo through release-facts.sh" || fail "build-linux-tarball.sh has its own check"
grep -q 'release-facts.sh pin' .github/workflows/release.yml && ok "verify checks the screenshots' pin through release-facts.sh" || fail "verify does not check the pin"
grep -q 'release-facts.sh changelog' .github/workflows/release.yml && ok "verify checks the CHANGELOG through release-facts.sh" || fail "verify has its own check"
[ "$(grep -c "RELEASE_DRY_RUN: \${{ github.event_name == 'push' && github.ref_type == 'tag' && 'false' || 'true' }}" .github/workflows/release.yml)" = 2 ] && ok "verify and the Linux job both derive the dry run from the event" || fail "RELEASE_DRY_RUN is not derived from the event in both jobs"

echo "-- the Flathub evidence (RFC-074 §19.3, §20): a job that runs on every run and holds nothing back"
python3 -I - "$WORKFLOW" <<'WIRING'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
text = re.sub(r"^\s*#.*\n", "", text, flags=re.M)
jobs = {m.group(1): m.group(2) for m in re.finditer(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", text.split("\njobs:\n", 1)[1], re.M | re.S)}
problems = []
job = jobs.get("flathub-evidence")
if job is None:
    problems.append("there is no flathub-evidence job")
else:
    if not re.search(r"^    needs: verify$", job, re.M): problems.append("it does not wait for verify alone")
    if not re.search(r"^    continue-on-error: true$", job, re.M): problems.append("it can turn the run red")
    if re.search(r"^    if:", job, re.M): problems.append("it has a condition: a dry run would skip it")
    if "scripts/flatpak-evidence.sh" not in job: problems.append("it does not run the script")
    if not re.search(r"^        if: always\(\)\n        uses: actions/upload-artifact@", job, re.M): problems.append("it does not publish its result when it fails")
    if not re.search(r"^          name: flathub-evidence$", job, re.M): problems.append("its artifact has another name")
    if not re.search(r"^          fetch-depth: 0$", job, re.M): problems.append("its checkout has no history")
    if re.search(r"secrets\.|environment:|id-token", job): problems.append("it holds a credential or an environment")
for name, body in jobs.items():
    m = re.search(r"^    needs: \[?([^\]\n]*)\]?$", body, re.M)
    if m and "flathub-evidence" in [n.strip() for n in m.group(1).split(",")]:
        problems.append(f"{name} waits for the evidence: it would hold the release")
print("\n".join(problems))
sys.exit(1 if problems else 0)
WIRING
[ $? -eq 0 ] && ok "release.yml: the Flathub evidence runs on every run and no job waits for it" || fail "the Flathub evidence is not wired (above)"
grep -q 'flatpak-evidence.sh' scripts/flatpak-evidence.sh && grep -qF 'Manifest-by' scripts/flatpak-evidence.sh && ok "the evidence script says who wrote the manifest" || fail "the evidence script does not say whose the manifest is"

echo "-- publishing with no click (RFC-091 §8): the wiring of release.yml"
cat > "$tmp/wiring-publishing.py" <<'WIRING'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
raw = text
text = re.sub(r"^\s*#.*\n", "", text, flags=re.M)   # comments say things the file does not do
on_block, jobs_block = text.split("\njobs:\n", 1)
on_block = on_block.split("\npermissions:", 1)[0]
jobs = {m.group(1): m.group(2) for m in re.finditer(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", jobs_block, re.M | re.S)}
problems = []
CHECKS = ("verify", "package", "linux", "windows-checks")
TAG_PUSH = r"github\.event_name == 'push' && github\.ref_type == 'tag'"
def needs(job):
    m = re.search(r"^    needs: \[([^\]]*)\]$", jobs.get(job, ""), re.M)
    return {n.strip() for n in m.group(1).split(",")} if m else set()
def has(job, pattern, what):
    if not re.search(pattern, jobs.get(job, ""), re.M):
        problems.append(f"{job}: {what}")
def env_of(job):
    m = re.search(r"^    environment: (\S+)$", jobs.get(job, ""), re.M)
    return m.group(1) if m else None
for job in ("store-check", "release", "crates", "publish"):
    if job not in jobs:
        problems.append(f"{job}: there is no such job")
if "approve" in jobs:
    problems.append("approve: the click was withdrawn (RFC-091 §8.2); a job of that name waits for nobody")
if not problems:
    # every check, directly, before each publishing job; the Store's credentials before the first of them
    for job, wanted in (("store-check", CHECKS), ("release", CHECKS + ("store-check",)),
                        ("crates", CHECKS + ("release",)), ("publish", CHECKS + ("release", "crates"))):
        for n in wanted:
            if n not in needs(job):
                problems.append(f"{job}: does not need {n}")
    # a manual run is a dry run, and a rerun keeps its event: only the push of a tag runs these
    for job in ("store-check", "release", "crates"):
        has(job, r"^    if: \$\{\{ " + TAG_PUSH + r" \}\}$", "does not run only on the push of a tag")
    has("publish", r"^    if: \$\{\{ vars\.STORE_PUBLISH == 'true' && " + TAG_PUSH + r" \}\}$", "does not run only on the push of a tag, and only when STORE_PUBLISH is true")
    for job, body in jobs.items():
        for m in re.finditer(r"^    if: (.*)$", body, re.M):
            if re.search(r"\b(always|failure|cancelled)\(\)", m.group(1)):
                problems.append(f"{job}: its `if` can run after a failed or skipped check ({m.group(1)})")
    # there is no switch: the trigger has no dry_run input, and nothing reads one
    if re.search(r"dry_run", text):
        problems.append("dry_run: an input of that name came back (a manual run is always a dry run)")
    inputs = re.findall(r"^      (\w+):$", on_block.split("workflow_dispatch:", 1)[1], re.M) if "workflow_dispatch:" in on_block else []
    if inputs != ["tag"]:
        problems.append(f"workflow_dispatch has the inputs {inputs}, not the tag alone")
    if sorted(re.findall(r"^  (\w+):", on_block, re.M)) != ["push", "workflow_dispatch"]:
        problems.append("the workflow has a trigger besides a pushed tag and a manual run")
    for name in re.findall(r"github\.event\.inputs\.(\w+)", text):
        if name != "tag":
            problems.append(f"an input named {name} is read")
    # the dry run is derived from the event, in one expression, in the two jobs that tell a script
    want = "${{ github.event_name == 'push' && github.ref_type == 'tag' && 'false' || 'true' }}"
    said = re.findall(r"^\s*RELEASE_DRY_RUN: (.*)$", text, re.M)
    if said != [want, want]:
        problems.append(f"RELEASE_DRY_RUN is not {want} in verify and linux: {said}")
    # the environments: each publishing job has its own, and nothing is named for an approval
    for job, want_env in (("store-check", "microsoft-store"), ("release", "github-release"), ("crates", "crates-io"), ("publish", "microsoft-store")):
        if env_of(job) != want_env:
            problems.append(f"{job}: is on environment {env_of(job)}, not {want_env}")
    for job in jobs:
        if env_of(job) and job not in ("store-check", "release", "crates", "publish"):
            problems.append(f"{job}: has an environment of its own ({env_of(job)})")
    if "release-approval" in text:
        problems.append("release-approval: an environment of that name is named (there is no approval)")
    # store-check only reads (RFC-091 §8.7): the CLI's commands in it are reconfigure and apps get
    body = jobs["store-check"]
    for m in re.finditer(r"\bmsstore\s+(\w+)(?:\s+(\w+))?", body):
        if m.group(1) != "reconfigure" and (m.group(1), m.group(2)) != ("apps", "get"):
            problems.append(f"store-check: runs `msstore {m.group(1)} {m.group(2) or ''}`: it may only read")
    # RFC-091 §8.9 d: the CLI is the pinned one, its bytes checked, in the two jobs that hold the Store's secret
    if "apppublisher" in text:
        problems.append("an action installs the Store CLI at `latest` again (microsoft-store-apppublisher)")
    for job, install, checkout in (("store-check", r'^        run: bash scripts/install-msstore\.sh "\$RUNNER_TEMP/msstore"$', r"^        uses: actions/checkout@[0-9a-f]{40} # v"),
                                   ("publish", r'^        run: bash tag/scripts/install-msstore\.sh "\$RUNNER_TEMP/msstore"$', r"^      - uses: actions/checkout@[0-9a-f]{40} # v")):
        jb = jobs[job]
        mi, mc = re.search(install, jb, re.M), re.search(checkout, jb, re.M)
        first = re.search(r"\bmsstore reconfigure\b", jb)
        if not mc:
            problems.append(f"{job}: has no pinned checkout of the tag's files (the scripts are not in the runner's workspace)")
        if not mi:
            problems.append(f"{job}: does not install the Store CLI through scripts/install-msstore.sh")
        if mc and mi and not mc.start() < mi.start():
            problems.append(f"{job}: installs the Store CLI before it has the tag's files")
        if mi and first and not mi.start() < first.start():
            problems.append(f"{job}: signs in before it has installed the Store CLI")
        co = re.search(r"uses: actions/checkout@.*?(?=^      - |\Z)", jb, re.M | re.S)
        if co and not re.search(r"^          ref: \$\{\{ github\.event\.inputs\.tag \|\| github\.ref \}\}$", co.group(0), re.M):
            problems.append(f"{job}: its checkout is not of the tag")
        if co and "persist-credentials: false" not in co.group(0):
            problems.append(f"{job}: its checkout keeps the token")
    # RFC-091 §8.10 a: `package` runs in every dry run, so it rehearses the install the two Store jobs make: the
    # same script, after the tag's files, in every run: no condition, no secret, and nothing that lets it fail quietly
    pk = jobs["package"]
    pk_steps = re.split(r"^      - ", pk.split("    steps:\n", 1)[1], flags=re.M)[1:]
    rehearsal = [s for s in pk_steps if 'run: bash scripts/install-msstore.sh "$RUNNER_TEMP/msstore"' in s]
    if len(rehearsal) != 1:
        problems.append(f"package: has {len(rehearsal)} steps that install the Store CLI, not one (a dry run would not rehearse the install)")
    else:
        s = rehearsal[0]
        for what, bad in (("a condition", r"^        if:"), ("continue-on-error", r"continue-on-error"), ("a secret", r"secrets\.")):
            if re.search(bad, s, re.M):
                problems.append(f"package: the step that installs the Store CLI has {what}")
        if not re.search(r"^        shell: bash$", s, re.M):
            problems.append("package: the step that installs the Store CLI is not in bash")
        if not pk_steps.index(s) > 0 or "actions/checkout@" not in pk_steps[0]:
            problems.append("package: the step that installs the Store CLI is not after the checkout of the tag")
    if not re.search(r"^          path: tag$", jobs["publish"], re.M):
        problems.append("publish: its checkout is not into its own folder (it would delete the package it downloaded)")
    # RFC-091 §8.12/§8.13: the CLI stops before the commit, the script sets and reads back the notes and commits, last
    pub_steps = re.split(r"^      - ", jobs["publish"].split("    steps:\n", 1)[1], flags=re.M)[1:]
    i_pub = [i for i, s in enumerate(pub_steps) if re.search(r"msstore publish", s)]
    i_notes = [i for i, s in enumerate(pub_steps) if "store-release-notes.sh" in s]
    i_conf = [i for i, s in enumerate(pub_steps) if "msstore reconfigure" in s]
    if len(i_pub) != 1:
        problems.append(f"publish: {len(i_pub)} steps run `msstore publish`, not one")
    else:
        if not re.search(r"^          --noCommit$", pub_steps[i_pub[0]], re.M):
            problems.append("publish: `msstore publish` is not given --noCommit: it would commit before the notes are set")
        if "continue-on-error" in pub_steps[i_pub[0]]:
            problems.append("publish: the step that runs `msstore publish` may fail quietly")
        if i_conf and i_conf[0] > i_pub[0]:
            problems.append("publish: the credentials are set after `msstore publish`")
    if len(i_notes) != 1:
        problems.append(f"publish: {len(i_notes)} steps run scripts/store-release-notes.sh, not one")
    else:
        n = pub_steps[i_notes[0]]
        if i_pub and i_notes[0] <= i_pub[0]:
            problems.append("publish: the notes' script does not run after `msstore publish`")
        if i_notes[0] != len(pub_steps) - 1:
            problems.append("publish: a step runs after the notes' script, which makes the commit")
        for what, bad in (("a condition", r"^        if:"), ("continue-on-error", r"continue-on-error")):
            if re.search(bad, n, re.M):
                problems.append(f"publish: the notes' step has {what}")
        for what, pattern in (("bash", r"^        shell: bash$"), ("a timeout", r"^        timeout-minutes: [0-9]+$"),
                              ("the tag's own script, with the package and the version", r'^        run: bash tag/scripts/store-release-notes\.sh "omriss-\$\{VERSION\}\.msix" "\$VERSION"$'),
                              ("the version from verify", r"^          VERSION: \$\{\{ needs\.verify\.outputs\.version \}\}$"),
                              ("the product ID from the secret", r"^          STORE_PRODUCT_ID: \$\{\{ secrets\.STORE_PRODUCT_ID \}\}$")):
            if not re.search(pattern, n, re.M):
                problems.append(f"publish: the notes' step has not {what}")
    for s in pub_steps:
        if re.search(r"msstore\s+submission|submission\s+(publish|update)", s) and "store-release-notes.sh" not in s:
            problems.append("publish: a step commits or changes the submission outside the script")
    for what, pattern in (("credentials", r"^        run: bash scripts/store-check\.sh credentials$"),
                          ("the app", r"^        run: bash scripts/store-check\.sh app$"),
                          ("a script in the tag's files", r"^        uses: actions/checkout@"),
                          ("a refused sign-in ends the job", r"if \(\$LASTEXITCODE -ne 0\) \{ throw ")):
        if not re.search(pattern, body, re.M):
            problems.append(f"store-check: does not check {what}")
    steps = re.split(r"^      - ", body.split("    steps:\n", 1)[1], flags=re.M)[1:]
    if len(steps) != 6:
        problems.append(f"store-check: has {len(steps)} steps, not 6")
    for s in steps:
        cond = re.search(r"^        if: (.*)$", s, re.M)
        if not cond or cond.group(1) not in ("${{ vars.STORE_PUBLISH == 'true' }}", "${{ vars.STORE_PUBLISH != 'true' }}"):
            problems.append("store-check: a step does not wait for STORE_PUBLISH: " + s.splitlines()[0])
    if sum("vars.STORE_PUBLISH != 'true'" in s for s in steps) != 1:
        problems.append("store-check: it does not say once that the Store is not switched on")
    # crates.io: trusted publishing, nothing stored, the token only for the job that publishes
    for job, body in jobs.items():
        if "id-token: write" in body and job != "crates":
            problems.append(f"{job}: has id-token: write (only crates may)")
    has("crates", r"^      id-token: write$", "has no id-token: write")
    has("crates", r"uses: rust-lang/crates-io-auth-action@[0-9a-f]{40} # v", "does not use the trusted-publishing action, pinned to a commit")
    has("crates", r"^          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$", "does not take its token from the action")
    has("crates", r'bash scripts/publish-crates\.sh "\$VERSION"', "does not publish through scripts/publish-crates.sh")
    has("crates", r"ref: \$\{\{ github\.event\.inputs\.tag \|\| github\.ref \}\}", "does not publish from the tag's tree")
    if re.search(r"secrets\.(CARGO|CRATES)[A-Z_]*", text):
        problems.append("a crates.io token is stored as a secret")
    if "Deferred by owner decision" in raw:
        problems.append("publish: still says it is deferred")
print("\n".join(problems))
sys.exit(1 if problems else 0)
WIRING
python3 -I -c 'import sys, yaml; d = yaml.safe_load(open(sys.argv[1], encoding="utf-8")); assert set(d["jobs"]) >= {"verify", "store-check", "release", "crates", "publish"}' .github/workflows/release.yml 2>"$tmp/yaml.out" && ok "release.yml is YAML, and has its jobs" || { fail "release.yml is not YAML (a colon and a space in a plain scalar, for one)"; cat "$tmp/yaml.out"; }
python3 -I "$tmp/wiring-publishing.py" .github/workflows/release.yml > "$tmp/wiring.out" 2>&1 && ok "release.yml: the checks, the Store's check and the three publishing jobs are wired as RFC-091 §8 says" || { fail "release.yml publishing is not wired"; cat "$tmp/wiring.out"; }

# Each mutation of the file must be caught. A mutation that changes nothing is a failure of the test.
mutate() { # LABEL PYTHON-EXPRESSION-ON-t   (job(t, name, old, new) edits one job's text; every expression must change something)
  python3 -I - "$2" > "$tmp/mutant.yml" <<'MUT'
import re, sys
def job(t, name, old, new):
    i = t.index("\n  %s:\n" % name) + 1
    m = re.search(r"^  [a-z-]+:\n", t[i + len(name) + 4:], re.M)
    j = len(t) if m is None else i + len(name) + 4 + m.start()
    assert old in t[i:j], "not in the job"
    return t[:i] + t[i:j].replace(old, new, 1) + t[j:]
t = open(".github/workflows/release.yml", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then fail "$1 (the mutation could not be made)"; return; fi
  if python3 -I "$tmp/wiring-publishing.py" "$tmp/mutant.yml" > "$tmp/mutant.out" 2>&1; then fail "$1: NOT caught"; else ok "$1: caught (says: $(head -n1 "$tmp/mutant.out"))"; fi
}
TAGIF="if: \${{ github.event_name == 'push' && github.ref_type == 'tag' }}"
for j in store-check release crates publish; do
  case $j in
    release) needs_list='verify, package, linux, windows-checks, store-check' ;;
    crates) needs_list='verify, package, linux, windows-checks, release' ;;
    publish) needs_list='verify, package, linux, windows-checks, release, crates' ;;
    store-check) needs_list='verify, package, linux, windows-checks' ;;
  esac
  for n in verify package linux windows-checks; do
    mutate "$j stops needing $n" "t=job(t,'$j','needs: [$needs_list]','needs: [$(printf '%s' "$needs_list" | sed -e "s/\b$n, //;s/, $n\b//")]')"
  done
done
mutate "release stops needing store-check" "t=job(t,'release','needs: [verify, package, linux, windows-checks, store-check]','needs: [verify, package, linux, windows-checks]')"
mutate "crates stops waiting for the release" "t=job(t,'crates','needs: [verify, package, linux, windows-checks, release]','needs: [verify, package, linux, windows-checks]')"
mutate "publish stops needing crates (the order is broken)" "t=job(t,'publish','linux, windows-checks, release, crates]','linux, windows-checks, release]')"
mutate "release runs on a manual run" "t=job(t,'release',\"    $TAGIF\n\",'')"
mutate "crates runs on a manual run" "t=job(t,'crates',\"    $TAGIF\n\",'')"
mutate "publish runs on a manual run" "t=job(t,'publish',\" && github.event_name == 'push' && github.ref_type == 'tag' }}\",\" }}\")"
mutate "store-check runs on a manual run" "t=job(t,'store-check',\"    $TAGIF\n\",'')"
mutate "release no longer requires the ref to be a tag" "t=job(t,'release',\" && github.ref_type == 'tag'\",'')"
mutate "publish no longer needs STORE_PUBLISH" "t=job(t,'publish',\"vars.STORE_PUBLISH == 'true' && \",'')"
mutate "a job runs even after a failed check" "t=job(t,'crates',\"$TAGIF\",\"if: \${{ always() }}\")"
mutate "a dry_run input is back" "t=t.replace('        required: true\n','        required: true\n      dry_run:\n        type: boolean\n        default: false\n',1)"
mutate "a job is on the release-approval environment" "t=job(t,'linux','  linux:\n    needs: verify\n','  linux:\n    needs: verify\n    environment: release-approval\n')"
mutate "an approve job is back" "t=t.replace('  store-check:\n','  approve:\n    needs: [verify]\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n\n  store-check:\n',1)"
mutate "a publishing job has no environment" "t=job(t,'crates','    environment: crates-io\n','')"
mutate "release is on the Store's environment" "t=job(t,'release','environment: github-release','environment: microsoft-store')"
mutate "store-check has no environment" "t=job(t,'store-check','    environment: microsoft-store\n','')"
mutate "another job takes an environment of its own" "t=t.replace('  linux:\n    needs: verify\n','  linux:\n    needs: verify\n    environment: my-own\n')"
mutate "a schedule trigger is added" "t=t.replace('  workflow_dispatch:\n','  schedule:\n    - cron: \"0 3 * * *\"\n  workflow_dispatch:\n',1)"
mutate "the dry run is read from the event alone (a tag is not required)" "t=t.replace(\"github.event_name == 'push' && github.ref_type == 'tag' && 'false' || 'true'\",\"github.event_name == 'push' && 'false' || 'true'\",1)"
mutate "the Linux job tells its script it is not a dry run" "t=job(t,'linux',\"github.event_name == 'push' && github.ref_type == 'tag' && 'false' || 'true'\",\"'false'\")"
mutate "store-check publishes" "t=job(t,'store-check',\"        run: bash scripts/store-check.sh app\n\",\"        run: bash scripts/store-check.sh app\n\n      - name: Publish\n        if: \${{ vars.STORE_PUBLISH == 'true' }}\n        run: msstore publish x.msix -id 1\n\")"
mutate "store-check submits" "t=job(t,'store-check',\"throw \\\"msstore reconfigure was refused\",\"msstore submission commit 1; throw \\\"msstore reconfigure was refused\")"
mutate "store-check does not check a refused sign-in" "t=job(t,'store-check','          if (\$LASTEXITCODE -ne 0) { throw \"msstore reconfigure was refused (\$LASTEXITCODE): the tenant, seller, client or secret is wrong\" }\n','')"
mutate "store-check does not ask for the app" "t=job(t,'store-check','bash scripts/store-check.sh app','echo app')"
mutate "store-check does not look at the credentials" "t=job(t,'store-check','bash scripts/store-check.sh credentials','echo credentials')"
mutate "store-check does not wait for STORE_PUBLISH (sign-in)" "t=job(t,'store-check',\"      - name: Sign in to Partner Center\n        if: \${{ vars.STORE_PUBLISH == 'true' }}\n\",\"      - name: Sign in to Partner Center\n\")"
mutate "the Store CLI action is back in store-check" "t=job(t,'store-check','        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n','        uses: microsoft/microsoft-store-apppublisher@15abd1c50fcc164b19cb240fb04ef3c49bf715a2\n')"
mutate "the Store CLI action is back in publish" "t=job(t,'publish','        shell: bash\n        run: bash tag/scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n','        uses: microsoft/microsoft-store-apppublisher@15abd1c50fcc164b19cb240fb04ef3c49bf715a2\n')"
mutate "store-check does not install the CLI" "t=job(t,'store-check','bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"','echo installed')"
mutate "publish does not install the CLI" "t=job(t,'publish','bash tag/scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"','echo installed')"
mutate "store-check has no checkout" "t=job(t,'store-check',\"      - name: The tag's files\n        if: \${{ vars.STORE_PUBLISH == 'true' }}\n        uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4.3.1\n        with:\n          ref: \${{ github.event.inputs.tag || github.ref }}\n          persist-credentials: false\n\n\",'')"
mutate "publish has no checkout" "t=job(t,'publish',\"      # The scripts below are the tag's own.\n      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4.3.1\n        with:\n          ref: \${{ github.event.inputs.tag || github.ref }}\n          persist-credentials: false\n          path: tag\n\n\",'')"
mutate "store-check's checkout is of main, not the tag" "t=job(t,'store-check','ref: \${{ github.event.inputs.tag || github.ref }}','ref: main')"
mutate "publish's checkout is of main, not the tag" "t=job(t,'publish','ref: \${{ github.event.inputs.tag || github.ref }}','ref: main')"
mutate "store-check's checkout keeps the token" "t=job(t,'store-check','          persist-credentials: false\n','')"
mutate "publish's checkout keeps the token" "t=job(t,'publish','          persist-credentials: false\n','')"
mutate "publish's checkout is over the package it downloaded" "t=job(t,'publish','          path: tag\n','')"
mutate "the dry run does not rehearse the install (the step is gone)" "t=job(t,'package','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        shell: bash\n        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n','')"
mutate "the rehearsal is in the wrong job (linux, which also runs in a dry run, but is not the Store's)" "t=job(t,'package','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        shell: bash\n        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n',''); t=job(t,'linux','      - name: Install Rust toolchain\n','      - name: The pinned Store CLI downloads\n        shell: bash\n        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n      - name: Install Rust toolchain\n')"
mutate "the rehearsal is skipped in a dry run" "t=job(t,'package','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        if: \${{ github.event_name == \'push\' }}\n')"
mutate "the rehearsal may fail quietly" "t=job(t,'package','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        continue-on-error: true\n')"
mutate "the rehearsal holds a secret" "t=job(t,'package','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        shell: bash\n','      - name: The pinned Store CLI downloads, and its bytes are the pinned ones\n        shell: bash\n        env:\n          X: \${{ secrets.SELLER_ID }}\n')"
mutate "the rehearsal comes before the checkout" "t=job(t,'package','      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4.3.1\n        with:\n          ref: \${{ github.event.inputs.tag || github.ref }}\n\n      # RFC-091 §8.10 a','      # RFC-091 §8.10 a'); t=job(t,'package','        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n','        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4.3.1\n        with:\n          ref: \${{ github.event.inputs.tag || github.ref }}\n\n')"
mutate "the rehearsal is doubled (a second install step, which could be another script)" "t=job(t,'package','        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n','        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n      - name: Again\n        shell: bash\n        run: bash scripts/install-msstore.sh \"\$RUNNER_TEMP/msstore\"\n\n')"
mutate "store-check signs in before the CLI is installed" "t=job(t,'store-check','      - name: Install the Microsoft Store CLI, as pinned and checked','      - name: Sign in first\n        run: msstore reconfigure --tenantId x\n\n      - name: Install the Microsoft Store CLI, as pinned and checked')"
mutate "publish reconfigures before the CLI is installed" "t=job(t,'publish','      - name: Install the Microsoft Store CLI, as pinned and checked','      - name: Reconfigure first\n        run: msstore reconfigure --tenantId x\n\n      - name: Install the Microsoft Store CLI, as pinned and checked')"
mutate "store-check no longer says the Store is off" "t=job(t,'store-check',\"        if: \${{ vars.STORE_PUBLISH != 'true' }}\n\",\"        if: \${{ vars.STORE_PUBLISH == 'true' }}\n\")"
mutate "the release job gets id-token: write" "t=t.replace('    environment: github-release\n    permissions:\n      contents: write','    environment: github-release\n    permissions:\n      contents: write\n      id-token: write')"
mutate "crates loses its id-token" "t=t.replace('      id-token: write\n','')"
mutate "the auth action is not pinned to a commit" "t=t.replace('crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1.0.6','crates-io-auth-action@v1')"
mutate "a crates.io token is stored as a secret" "t=t.replace('\${{ steps.auth.outputs.token }}','\${{ secrets.CARGO_REGISTRY_TOKEN }}')"
mutate "crates publishes from the dispatching ref, not the tag" "t=job(t,'crates','ref: \${{ github.event.inputs.tag || github.ref }}','ref: main')"
mutate "crates publishes by something else than the script" "t=t.replace('bash scripts/publish-crates.sh \"\$VERSION\"','cargo publish -p omriss-core')"
mutate "publish's msstore publish commits (no --noCommit)" "t=job(t,'publish','          --noCommit\n','')"
mutate "publish has no notes script" "t=job(t,'publish','        run: bash tag/scripts/store-release-notes.sh \"omriss-\${VERSION}.msix\" \"\$VERSION\"','        run: echo done')"
mutate "the notes script commits in the workflow instead" "t=job(t,'publish','        run: bash tag/scripts/store-release-notes.sh \"omriss-\${VERSION}.msix\" \"\$VERSION\"','        run: msstore submission publish \"\$STORE_PRODUCT_ID\"')"
mutate "the notes script runs before the CLI's publish" "t=job(t,'publish','      - name: The Store\'s \"What\'s new\", read back, and the commit\n        shell: bash\n        timeout-minutes: 45\n        env:\n          VERSION: \${{ needs.verify.outputs.version }}\n          STORE_PRODUCT_ID: \${{ secrets.STORE_PRODUCT_ID }}\n        run: bash tag/scripts/store-release-notes.sh \"omriss-\${VERSION}.msix\" \"\$VERSION\"\n',''); t=job(t,'publish','      - name: Publish package, not yet committed\n','      - name: The Store\'s \"What\'s new\", read back, and the commit\n        shell: bash\n        timeout-minutes: 45\n        env:\n          VERSION: \${{ needs.verify.outputs.version }}\n          STORE_PRODUCT_ID: \${{ secrets.STORE_PRODUCT_ID }}\n        run: bash tag/scripts/store-release-notes.sh \"omriss-\${VERSION}.msix\" \"\$VERSION\"\n\n      - name: Publish package, not yet committed\n')"
mutate "a step runs after the notes script" "t=t.rstrip('\n')+'\n\n      - name: Commit again\n        run: msstore submission publish x\n'"
mutate "the notes' step may fail quietly" "t=job(t,'publish','        timeout-minutes: 45\n','        timeout-minutes: 45\n        continue-on-error: true\n')"
mutate "the notes' step is conditional" "t=job(t,'publish','        timeout-minutes: 45\n','        timeout-minutes: 45\n        if: \${{ always() }}\n')"
mutate "the notes' step has no timeout" "t=job(t,'publish','        timeout-minutes: 45\n','')"
mutate "the notes' step is not bash" "t=job(t,'publish','        shell: bash\n        timeout-minutes: 45\n','        shell: pwsh\n        timeout-minutes: 45\n')"
mutate "the notes' step is not given the version" "t=job(t,'publish','omriss-\${VERSION}.msix\" \"\$VERSION\"','omriss-\${VERSION}.msix\" \"0.0.0\"')"
mutate "the CLI's publish step may fail quietly" "t=job(t,'publish','      - name: Publish package, not yet committed\n','      - name: Publish package, not yet committed\n        continue-on-error: true\n')"
mutate "a second msstore publish, which commits" "t=job(t,'publish','          --noCommit\n','          --noCommit\n\n      - name: Publish again\n        run: msstore publish x.msix -id 1\n')"
mutate "the credentials are set after the CLI's publish" "i=t.index('      - name: Reconfigure store credentials\n', t.index('\n  publish:\n')); j=t.index('      # RFC-091 §8.12, §8.13. The CLI makes'); blk=t[i:j]; t=t[:i]+t[j:]; k=t.index('          --noCommit\n')+len('          --noCommit\n'); t=t[:k]+'\n'+blk+t[k:]"
mutate "publish says it is deferred again" "t=t.replace('Switched on by the owner','Deferred by owner decision; switched on by the owner')"

echo "-- store-check.sh: the Store's answers faked, every case (RFC-091 §8.7)"
SC=scripts/store-check.sh
bash -n $SC && ok "store-check.sh parses" || fail "store-check.sh does not parse"
cat > "$tmp/fake-msstore" <<'FAKE'
#!/bin/sh
echo "$*" >> "$FAKE_LOG"
[ -n "${FAKE_ERR:-}" ] && printf '%s\n' "$FAKE_ERR" >&2
[ -n "${FAKE_OUT:-}" ] && printf '%b' "$FAKE_OUT"
exit "${FAKE_RC:-0}"
FAKE
chmod +x "$tmp/fake-msstore"
sc_bad=0; sc_say=1
# sc LABEL want(pass|fail) [WORDS-IN-THE-MESSAGE] ENV... -- args   (runs $SC_UNDER, which is the real script unless a mutant is under test)
sc() {
  local label=$1 want=$2 words=$3; shift 3
  local envs=()
  while [ "$1" != -- ]; do envs+=("$1"); shift; done
  shift
  : > "$tmp/log"
  if env FAKE_LOG="$tmp/log" MSSTORE="$tmp/fake-msstore" "${envs[@]}" bash "${SC_UNDER:-$SC}" "$@" > "$tmp/out" 2>&1; then got=pass; else got=fail; fi
  local good=1
  [ "$got" = "$want" ] || good=0
  [ -z "$words" ] || grep -qF -- "$words" "$tmp/out" || good=0
  if [ $good = 1 ]; then [ $sc_say = 1 ] && ok "$label"; else sc_bad=$((sc_bad + 1)); [ $sc_say = 1 ] && { fail "$label (wanted $want${words:+ saying '$words'}, got $got)"; cat "$tmp/out"; }; fi
}
JSON_NONE='{"Id":"9ABC","PrimaryName":"x","PendingApplicationSubmission":null,"LastPublishedApplicationSubmission":{"Id":"1"}}'
JSON_OMITTED='{"Id":"9ABC","PrimaryName":"x"}'
JSON_PENDING='{"Id":"9ABC","PendingApplicationSubmission":{"Id":"2","ResourceLocation":"applications/9ABC/submissions/2"}}'
JSON_PENDING_UPPER='{"ID":"9ABC","PENDINGAPPLICATIONSUBMISSION":{"ID":"2"}}'
JSON_PENDING_LOWER='{"id":"9ABC","pendingapplicationsubmission":{"id":"2"}}'
all_five=(AZURE_AD_TENANT_ID=t SELLER_ID=s AZURE_AD_APPLICATION_CLIENT_ID=c AZURE_AD_APPLICATION_SECRET=x STORE_PRODUCT_ID=9ABC)
store_cases() {
  sc "all five credentials: pass" pass "" "${all_five[@]}" -- credentials
  for name in AZURE_AD_TENANT_ID SELLER_ID AZURE_AD_APPLICATION_CLIENT_ID AZURE_AD_APPLICATION_SECRET STORE_PRODUCT_ID; do
    sc "$name unset: refused, and named" fail "$name" "${all_five[@]}" "$name=" -- credentials
  done
  sc "none of them: refused" fail "AZURE_AD_TENANT_ID" AZURE_AD_TENANT_ID= SELLER_ID= AZURE_AD_APPLICATION_CLIENT_ID= AZURE_AD_APPLICATION_SECRET= STORE_PRODUCT_ID= -- credentials
  sc "the app answers, nothing pending (null): pass" pass "no submission is pending" STORE_PRODUCT_ID=9ABC FAKE_OUT="$JSON_NONE" -- app
  sc "the app answers, the key omitted: pass" pass "no submission is pending" STORE_PRODUCT_ID=9ABC FAKE_OUT="$JSON_OMITTED" -- app
  sc "the app answers with a banner and CRLF lines: pass" pass "" STORE_PRODUCT_ID=9ABC FAKE_OUT="Loading...\r\n{\r\n  \"Id\": \"9ABC\",\r\n  \"PendingApplicationSubmission\": null\r\n}\r\n" -- app
  sc "a banner with a bracket in it before the answer: pass" pass "" STORE_PRODUCT_ID=9ABC FAKE_OUT="Loading [info] {x}\n$JSON_NONE\n" -- app
  sc "a submission is pending: refused, and says so" fail "pending" STORE_PRODUCT_ID=9ABC FAKE_OUT="$JSON_PENDING" -- app
  sc "a submission is pending, in capitals: refused" fail "pending" STORE_PRODUCT_ID=9ABC FAKE_OUT="$JSON_PENDING_UPPER" -- app
  sc "a submission is pending, in lower case: refused" fail "pending" STORE_PRODUCT_ID=9ABC FAKE_OUT="$JSON_PENDING_LOWER" -- app
  sc "msstore refuses (exit 255, nothing on stdout): refused, and says so" fail "refused" STORE_PRODUCT_ID=9ABC FAKE_RC=255 FAKE_ERR="Error!" -- app
  sc "msstore refuses but prints an application: still refused" fail "refused" STORE_PRODUCT_ID=9ABC FAKE_RC=1 FAKE_OUT="$JSON_NONE" -- app
  sc "msstore answers with nothing: refused" fail "not with an application" STORE_PRODUCT_ID=9ABC -- app
  sc "msstore answers with words: refused" fail "not with an application" STORE_PRODUCT_ID=9ABC FAKE_OUT="Could not find the Application." -- app
  sc "msstore answers with a list: refused" fail "not with an application" STORE_PRODUCT_ID=9ABC FAKE_OUT='[{"Id":"1"}]' -- app
  sc "msstore answers with an object that has no id: refused" fail "not with an application" STORE_PRODUCT_ID=9ABC FAKE_OUT='{"PrimaryName":"x"}' -- app
  sc "msstore answers with broken JSON: refused" fail "not with an application" STORE_PRODUCT_ID=9ABC FAKE_OUT='{"Id":' -- app
  sc "no product ID: refused" fail "STORE_PRODUCT_ID" STORE_PRODUCT_ID= FAKE_OUT="$JSON_NONE" -- app
  sc "no argument: usage" fail "usage" -- 
  sc "an unknown argument: usage" fail "usage" -- publish
  # it asks the Store one question, with the ID it is given, and nothing else
  sc "it asks for the app by the ID it is given" pass "" STORE_PRODUCT_ID=9XYZ FAKE_OUT="$JSON_NONE" -- app
  [ "$(cat "$tmp/log")" = "apps get 9XYZ" ] || { sc_bad=$((sc_bad + 1)); [ $sc_say = 1 ] && fail "it ran more than 'apps get 9XYZ': $(cat "$tmp/log")"; }
  [ $sc_say = 1 ] && [ "$(cat "$tmp/log")" = "apps get 9XYZ" ] && ok "it ran 'msstore apps get <id>' and nothing else"
  # the file itself: one call of the CLI, and it is a read
  [ "$(grep -c '"\$msstore"' "${SC_UNDER:-$SC}")" = 1 ] && grep '"\$msstore"' "${SC_UNDER:-$SC}" | grep -q 'apps get "\$STORE_PRODUCT_ID"' && { [ $sc_say = 1 ] && ok "the script calls the CLI once, to get the app"; } || { sc_bad=$((sc_bad + 1)); [ $sc_say = 1 ] && fail "the script calls the CLI otherwise than once, to get the app"; }
}
store_cases
[ "$sc_bad" = 0 ] || fail "store-check.sh: $sc_bad cases failed (above)"
# Every mutation of the script must fail at least one case.
sc_say=0
mutate_sc() { # LABEL PYTHON-EXPRESSION-ON-t
  python3 -I - "$2" > "$tmp/sc-mutant.sh" <<'MUT'
import sys
t = open("scripts/store-check.sh", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then sc_say=1; fail "$1 (the mutation could not be made)"; sc_say=0; return; fi
  sc_bad=0; SC_UNDER="$tmp/sc-mutant.sh" store_cases; unset SC_UNDER
  if [ "$sc_bad" -gt 0 ]; then sc_say=1; ok "$1: caught ($sc_bad cases failed)"; sc_say=0; else sc_say=1; fail "$1: NOT caught"; sc_say=0; fi
}
mutate_sc "a pending submission is let through" "t=t.replace('    sys.exit(4)\n','    pass\n')"
mutate_sc "the key is read with its case" "t=t.replace('str(k).lower()','str(k)')"
mutate_sc "a refused msstore is let through" "t=t.replace('if [ \$rc -ne 0 ]; then\n    echo \"::group','if false; then\n    echo \"::group')"
mutate_sc "an answer that is not an application is let through" "t=t.replace('    *) die \"msstore apps get answered','    *) true; : \"msstore apps get answered')"
mutate_sc "an object with no id is let through" "t=t.replace('if \"id\" not in keys:\n    sys.exit(3)\n','')"
mutate_sc "a list is let through" "t=t.replace('if not isinstance(app, dict):\n    sys.exit(3)\n','app = {\"id\": 1}\n')"
mutate_sc "text before the answer is not skipped" "t=t.replace('i = m.start(1)','i = 0')"
mutate_sc "an empty pending object is a pending one" "t=t.replace('(None, \"\", {}, [])','(None,)')"
mutate_sc "the product ID is not passed" "t=t.replace('apps get \"\$STORE_PRODUCT_ID\"','apps get')"
mutate_sc "the script publishes" "t=t.replace('apps get \"\$STORE_PRODUCT_ID\"','publish \"\$STORE_PRODUCT_ID\"')"
mutate_sc "the script asks twice" "t=t.replace('  rc=\$?\n  if [ \$rc -ne 0 ]; then','  rc=\$?\n  \"\$msstore\" apps get \"\$STORE_PRODUCT_ID\" >/dev/null 2>&1\n  if [ \$rc -ne 0 ]; then',1)"
mutate_sc "a missing credential is let through" "t=t.replace('if [ \${#missing[@]} -ne 0 ]; then','if false; then')"
mutate_sc "an empty STORE_PRODUCT_ID is let through (app)" "t=t.replace('  [ -n \"\${STORE_PRODUCT_ID:-}\" ] || die \"STORE_PRODUCT_ID is not set\"\n','')"
sc_say=1

echo "-- install-msstore.sh: the Store CLI, pinned and checked (RFC-091 §8.9 d), the download faked, every case"
IM=scripts/install-msstore.sh
bash -n $IM && ok "install-msstore.sh parses" || fail "install-msstore.sh does not parse"
# the real pin: three lines, each once, in the form the script insists on
python3 -I - scripts/msstore-cli.pin <<'PY' && ok "msstore-cli.pin: a version, a zip and a SHA-256, once each, well formed" || fail "msstore-cli.pin is not well formed"
import re, sys
lines = [l.rstrip("\r\n") for l in open(sys.argv[1], encoding="utf-8") if l.strip() and not l.startswith("#")]
keys = [l.split(" ", 1)[0] for l in lines]
assert sorted(keys) == ["asset", "sha256", "version"], keys
v = dict(l.split(" ", 1) for l in lines)
assert re.fullmatch(r"\d+\.\d+\.\d+", v["version"]), v["version"]
assert re.fullmatch(r"[A-Za-z0-9._-]+\.zip", v["asset"]), v["asset"]
assert re.fullmatch(r"[0-9a-f]{64}", v["sha256"]), v["sha256"]
PY
python3 -I - "$tmp" <<'PY'
import hashlib, os, sys, zipfile
d = sys.argv[1]
def make(name, files):
    with zipfile.ZipFile(os.path.join(d, name), "w") as z:
        for n, c in files:
            z.writestr(n, c)
exe = lambda v: "#!/bin/sh\necho %s\n" % v
base = [("libSkiaSharp.dll", "dll"), ("msstore.pdb", "symbols"), ("_manifest/spdx.json", "{}")]
make("ms-good.zip", [("msstore.exe", exe("0.4.5.3+abc123"))] + base)
make("ms-other.zip", [("msstore.exe", exe("0.4.5.3+abc123")), ("evil.dll", "replaced")] + base)
make("ms-noexe.zip", base)
make("ms-slip.zip", [("msstore.exe", exe("0.4.5.3+abc123")), ("../escape.txt", "out")])
make("ms-version.zip", [("msstore.exe", exe("9.9.9.1+abc123"))] + base)
for n in ("good", "noexe", "slip", "version"):
    open(os.path.join(d, f"ms-{n}.sha"), "w").write(hashlib.sha256(open(os.path.join(d, f"ms-{n}.zip"), "rb").read()).hexdigest())
PY
good_sha=$(cat "$tmp/ms-good.sha")
pin_of() { printf '# a pin\nversion %s\nasset %s\nsha256 %s\n' "$1" "$2" "$3" > "$tmp/ms.pin"; }
printf '#!/bin/sh\necho "$*" >> "$FAKE_LOG"\n[ -n "${FAKE_FAIL:-}" ] && exit 22\nout=; prev=\nfor a in "$@"; do [ "$prev" = -o ] && out=$a; prev=$a; done\ncp "$FAKE_ZIP" "$out"\n' > "$tmp/fake-curl-ms"
chmod +x "$tmp/fake-curl-ms"
ms_bad=0; ms_say=1
# ms LABEL want(pass|fail) WORDS ENV...   (a fresh DEST and GITHUB_PATH each time; the pin is $tmp/ms.pin unless PIN is given)
ms() {
  local label=$1 want=$2 words=$3; shift 3
  rm -rf "$tmp/ms-dest" "$tmp/ms-escape.txt" "$tmp/escape.txt"; : > "$tmp/ms-path"; : > "$tmp/ms-log"
  if env PIN="$tmp/ms.pin" CURL="$tmp/fake-curl-ms" FAKE_LOG="$tmp/ms-log" FAKE_ZIP="$tmp/ms-good.zip" GITHUB_PATH="$tmp/ms-path" "$@" \
       bash "${MS_UNDER:-$IM}" "$tmp/ms-dest" > "$tmp/ms-out" 2>&1; then got=pass; else got=fail; fi
  local good=1
  [ "$got" = "$want" ] || good=0
  [ -z "$words" ] || grep -qF -- "$words" "$tmp/ms-out" || good=0
  if [ $good = 1 ]; then [ $ms_say = 1 ] && ok "$label"; else ms_bad=$((ms_bad + 1)); [ $ms_say = 1 ] && { fail "$label (wanted $want${words:+ saying '$words'}, got $got)"; cat "$tmp/ms-out"; }; fi
}
ms_check() { # label, a shell test on the state the last ms left
  if eval "$2"; then [ $ms_say = 1 ] && ok "$1"; else ms_bad=$((ms_bad + 1)); [ $ms_say = 1 ] && fail "$1"; fi
}
ms_cases() {
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$good_sha"
  ms "the pinned bytes: installed" pass "as pinned"
  ms_check "msstore.exe and the libraries are unpacked" '[ -x "$tmp/ms-dest/msstore.exe" ] && [ -f "$tmp/ms-dest/libSkiaSharp.dll" ]'
  ms_check "debugging symbols and the build manifest are not" '[ ! -e "$tmp/ms-dest/msstore.pdb" ] && [ ! -e "$tmp/ms-dest/_manifest" ]'
  ms_check "its folder goes onto the next steps' PATH" 'grep -q "ms-dest" "$tmp/ms-path"'
  ms_check "it asks github.com, for this version and this asset, over https only" 'grep -q "^--fail .*--proto =https --proto-redir =https -o .* https://github.com/microsoft/msstore-cli/releases/download/v0.4.5/MSStoreCLI-win-x64.zip$" "$tmp/ms-log"'
  ms_check "and asks once" '[ "$(wc -l < "$tmp/ms-log")" = 1 ]'
  ms "no GITHUB_PATH (a run by hand): installed, nothing appended" pass "as pinned" GITHUB_PATH=
  ms "other bytes at the same name: refused, and says why" fail "is not the pinned one" FAKE_ZIP="$tmp/ms-other.zip"
  ms_check "and nothing was unpacked, no folder made, no PATH" '[ ! -e "$tmp/ms-dest" ] && [ ! -s "$tmp/ms-path" ]'
  ms "the download fails: refused" fail "could not download" FAKE_FAIL=1
  ms_check "and nothing was unpacked" '[ ! -e "$tmp/ms-dest" ]'
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$(printf '%s' "$good_sha" | tr a-f A-F)"
  ms "the hash in capitals: refused as malformed" fail "64 lowercase hex digits"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "${good_sha:0:63}"
  ms "a short hash: refused as malformed" fail "64 lowercase hex digits"
  last=${good_sha: -1}; other=a; [ "$last" = a ] && other=b
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "${good_sha:0:63}$other"
  ms "a hash that differs from the file's in its last digit only: refused" fail "is not the pinned one"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$(printf '%064d' 0)"
  ms "a hash that is another file's: refused" fail "is not the pinned one"
  pin_of latest MSStoreCLI-win-x64.zip "$good_sha"
  ms "the version 'latest': refused" fail "not X.Y.Z"
  pin_of 0.4.5 ../MSStoreCLI-win-x64.zip "$good_sha"
  ms "an asset with a path in it: refused" fail "not the name of a zip"
  pin_of 0.4.5 MSStoreCLI-win-x64.exe "$good_sha"
  ms "an asset that is not a zip: refused" fail "not the name of a zip"
  printf 'version 0.4.5\nasset MSStoreCLI-win-x64.zip\n' > "$tmp/ms.pin"
  ms "a pin with no hash: refused" fail "has 0 lines beginning 'sha256'"
  printf 'version 0.4.5\nversion 0.4.4\nasset MSStoreCLI-win-x64.zip\nsha256 %s\n' "$good_sha" > "$tmp/ms.pin"
  ms "a pin that says the version twice: refused" fail "has 2 lines beginning 'version'"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$good_sha"
  ms "no pin file: refused" fail "no pin file" PIN="$tmp/none.pin"
  ms "it says which version it installed" pass "msstore says 0.4.5.3+abc123"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$(cat "$tmp/ms-version.sha")"
  ms "pinned bytes whose msstore.exe says another version: refused" fail "says '9.9.9.1+abc123', not 0.4.5" FAKE_ZIP="$tmp/ms-version.zip"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$(cat "$tmp/ms-noexe.sha")"
  ms "pinned bytes with no msstore.exe: refused" fail "has no msstore.exe" FAKE_ZIP="$tmp/ms-noexe.zip"
  pin_of 0.4.5 MSStoreCLI-win-x64.zip "$(cat "$tmp/ms-slip.sha")"
  ms "pinned bytes with an entry outside the folder: refused" fail "outside" FAKE_ZIP="$tmp/ms-slip.zip"
  ms_check "and nothing was written there" '[ ! -e "$tmp/escape.txt" ] && [ ! -e "$tmp/ms-dest/../escape.txt" ]'
  if env PIN="$tmp/ms.pin" bash "${MS_UNDER:-$IM}" > "$tmp/ms-out" 2>&1 || ! grep -qF usage "$tmp/ms-out"; then ms_bad=$((ms_bad + 1)); [ $ms_say = 1 ] && fail "no folder given: usage"; else [ $ms_say = 1 ] && ok "no folder given: usage"; fi
}
ms_cases
[ "$ms_bad" = 0 ] || fail "install-msstore.sh: $ms_bad cases failed (above)"
ms_say=0
mutate_ms() { # LABEL PYTHON-EXPRESSION-ON-t
  python3 -I - "$2" > "$tmp/ms-mutant.sh" <<'MUT'
import sys
t = open("scripts/install-msstore.sh", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then ms_say=1; fail "$1 (the mutation could not be made)"; ms_say=0; return; fi
  ms_bad=0; MS_UNDER="$tmp/ms-mutant.sh" ms_cases; unset MS_UNDER
  if [ "$ms_bad" -gt 0 ]; then ms_say=1; ok "$1: caught ($ms_bad cases failed)"; ms_say=0; else ms_say=1; fail "$1: NOT caught"; ms_say=0; fi
}
mutate_ms "the hash is not compared" "t=t.replace('if [ \"\$got\" != \"\$want\" ]; then','if false; then')"
mutate_ms "the hash is compared the wrong way round" "t=t.replace('if [ \"\$got\" != \"\$want\" ]; then','if [ \"\$got\" = \"\$want\" ]; then')"
mutate_ms "the hash is compared with the first characters only" "t=t.replace('if [ \"\$got\" != \"\$want\" ]; then','if [ \"\${got:0:8}\" != \"\${want:0:8}\" ]; then')"
mutate_ms "a mismatch only warns" "t=t.replace('  die \"the downloaded \$asset is not the pinned one','  echo \"the downloaded \$asset is not the pinned one')"
mutate_ms "a download that failed goes on" "t=t.replace('  || die \"could not download \$url\"','  || true')"
mutate_ms "the pinned hash is not required to be well formed" "t=t.replace('[[ \"\$want\" =~ ^[0-9a-f]{64}\$ ]] || die','true || die')"
mutate_ms "the version may be anything" "t=t.replace('[[ \"\$version\" =~ ^[0-9]+\\\\.[0-9]+\\\\.[0-9]+\$ ]] || die','true || die')"
mutate_ms "the asset may be anything" "t=t.replace('[[ \"\$asset\" =~ ^[A-Za-z0-9._-]+\\\\.zip\$ ]] || die','true || die')"
mutate_ms "a pin may say a thing twice" "t=t.replace('  [ \"\$n\" -eq 1 ] || die','  [ \"\$n\" -ge 1 ] || die')"
mutate_ms "the download may leave https" "t=t.replace(\"--proto '=https' --proto-redir '=https' \",'')"
mutate_ms "the download comes from another place" "t=t.replace('releases/download}','releases/latest/download}')"
mutate_ms "the version is not the pinned one in the address" "t=t.replace('url=\"\$base/v\$version/\$asset\"','url=\"\$base/vlatest/\$asset\"')"
mutate_ms "an entry outside the folder is written" "t=t.replace('            sys.exit(f\"{name} would be written outside {dest}\")','            pass')"
mutate_ms "the debugging symbols are unpacked" "t=t.replace('name.endswith(\".pdb\") or ','')"
mutate_ms "the build manifest is unpacked" "t=t.replace(' or name.startswith(\"_manifest/\")','')"
mutate_ms "a missing msstore.exe is let through" "t=t.replace('[ -f \"\$dest/msstore.exe\" ] || die','true || die')"
mutate_ms "the version msstore says is not looked at" "t=t.replace('  *) die \"msstore.exe says','  *) true; : \"msstore.exe says')"
mutate_ms "the folder is not put on the PATH" "t=t.replace('if [ -n \"\${GITHUB_PATH:-}\" ]; then','if false; then')"
mutate_ms "the folder is made before the hash is checked" "t=t.replace('got=\$(sha256sum','mkdir -p \"\$dest\"; got=\$(sha256sum')"
ms_say=1

echo "-- store-release-notes.sh: the Store's \"What's new\", the CLI, curl and the upload faked, every case (RFC-091 §8.12, §8.13)"
RN=scripts/store-release-notes.sh
bash -n $RN && ok "store-release-notes.sh parses" || fail "store-release-notes.sh does not parse"
cat > "$tmp/fake-rn-msstore" <<'FAKE'
#!/usr/bin/env python3
import json, os, sys
d = os.environ["FAKE_DIR"]; env = os.environ.get
def rd(n, default=None):
    p = os.path.join(d, n)
    return open(p, encoding="utf-8").read() if os.path.exists(p) else default
def wr(n, s): open(os.path.join(d, n), "w", encoding="utf-8").write(s)
args = sys.argv[1:]
open(os.path.join(d, "log"), "a", encoding="utf-8").write(" ".join(args) + "\n")
URL = "https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030"
def initial():
    kind = env("FAKE_KIND", "two")
    en = {"BaseListing": {"Title": "omriss", "Description": "An editor", "ReleaseNotes": "old notes", "Keywords": ["a"], "Images": []}, "PlatformOverrides": {}}
    ja = {"BaseListing": {"Title": "オムリス", "Description": "エディタ", "ReleaseNotes": None}}
    s = {"Id": "1152921504", "Pricing": {"PriceId": "Free"}, "Listings": {"en-us": en, "ja-jp": ja},
         "ApplicationPackages": [{"FileName": "omriss-0.19.1.msix", "FileStatus": "PendingUpload", "Id": None}],
         "FileUploadUrl": URL, "Status": "PendingCommit", "StatusDetails": {"Errors": []}}
    if kind == "one": s["Listings"] = {"en-us": en}
    if kind == "nolistings": s["Listings"] = {}
    if kind == "nolistingkey": del s["Listings"]
    if kind == "nobase": s["Listings"]["ja-jp"] = {"PlatformOverrides": {}}
    if kind == "nopkg": s["ApplicationPackages"] = []
    if kind == "lowercase": s = {k.lower(): v for k, v in s.items()}
    return s
if rd("state.json") is None: wr("state.json", json.dumps(initial(), ensure_ascii=False))
state = json.loads(rd("state.json")); phase = rd("phase", "draft")
if env("FAKE_ERR"): sys.stderr.write(env("FAKE_ERR") + "\n")
def emit(obj):
    sys.stdout.write(env("FAKE_BANNER", "").replace("\\n", "\n") + json.dumps(obj, indent=2, ensure_ascii=True) + "\n")
cmd = args[:2]
if cmd == ["apps", "get"]:
    n = int(rd("apps.n", "0")) + 1; wr("apps.n", str(n))
    mode = env("FAKE_PENDING_LATE") if (env("FAKE_PENDING_LATE") and n >= 2) else env("FAKE_PENDING", "ours")
    emit({"Id": "9ABC", "PendingApplicationSubmission": {"none": None, "ours": {"Id": state.get("Id", state.get("id"))}, "other": {"Id": "OTHER"}}[mode]})
elif cmd == ["submission", "get"]:
    if env("FAKE_GET_RC"): sys.exit(int(env("FAKE_GET_RC")))
    if env("FAKE_GET_RAW") is not None: sys.stdout.write(env("FAKE_GET_RAW") + "\n"); sys.exit(0)
    out = dict(state)
    if phase == "committed":
        n = int(rd("poll.n", "0")); wr("poll.n", str(n + 1))
        sts = env("FAKE_STATUSES", "CommitStarted,PreProcessing").split(",")
        out[next((k for k in out if k.lower() == "status"), "Status")] = sts[min(n, len(sts) - 1)]
        if env("FAKE_STATUS_ERRORS"): out["StatusDetails"] = {"Errors": json.loads(env("FAKE_STATUS_ERRORS"))}
        if env("FAKE_POLL_ID"): out["Id"] = env("FAKE_POLL_ID")
    emit(out)
elif cmd == ["submission", "update"]:
    body = sys.stdin.read(); wr("update.json", body)
    if env("FAKE_UPDATE_RC"): sys.exit(int(env("FAKE_UPDATE_RC")))
    new = json.loads(body); a = env("FAKE_AFTER", "")
    if a == "drop_notes": list(new["Listings"].values())[-1]["BaseListing"]["ReleaseNotes"] = "old notes"
    if a == "pkg": new["ApplicationPackages"][0]["FileStatus"] = "Uploaded"
    if a == "pkg_gone": new["ApplicationPackages"] = []
    if a == "id": new["Id"] = "CHANGED"
    if a == "lang": new["Listings"]["fr-fr"] = new["Listings"].pop("ja-jp")
    if a == "url_none": del new["FileUploadUrl"]
    if a == "url_http": new["FileUploadUrl"] = URL.replace("https:", "http:")
    wr("state.json", json.dumps(new)); wr("phase", "updated"); emit(new)
elif cmd == ["submission", "publish"]:
    if env("FAKE_COMMIT_RC"): sys.exit(int(env("FAKE_COMMIT_RC")))
    wr("phase", "committed"); sys.stderr.write("Submission Committed with status CommitStarted\n")
else:
    sys.stderr.write("fake: not a command this script may run: %s\n" % " ".join(args)); sys.exit(99)
FAKE
cat > "$tmp/fake-rn-curl" <<'FAKE'
#!/bin/sh
echo "curl $*" >> "$FAKE_DIR/log"
cat > "$FAKE_DIR/curl.cfg"
prev=; for a in "$@"; do [ "$prev" = -T ] && cp "$a" "$FAKE_DIR/uploaded.zip"; prev=$a; done
[ -n "${FAKE_CURL_ERR:-}" ] && echo "$FAKE_CURL_ERR" >&2
[ -n "${FAKE_CURL_RC:-}" ] && exit "$FAKE_CURL_RC"
printf '%s' "${FAKE_CURL_CODE:-201}"
FAKE
chmod +x "$tmp/fake-rn-msstore" "$tmp/fake-rn-curl"
RN_TEXT="omriss 0.19.1. Release notes: https://github.com/acme/omriss/releases/tag/0.19.1"
rn_bad=0; rn_say=1
rn_ok() { # label, a shell test on the state the last rn left
  [ $rn_say = 0 ] && [ $rn_bad -gt 0 ] && return 0   # a mutant already caught: the rest need not run
  if eval "$2"; then [ $rn_say = 1 ] && ok "$1"; else rn_bad=$((rn_bad + 1)); [ $rn_say = 1 ] && fail "$1"; fi
}
# rn LABEL want(pass|fail) WORDS ENV... --   (a fresh world each time; RN_ZIP says what the CLI left; RN_A the arguments)
rn() {
  local label=$1 want=$2 words=$3; shift 3
  [ $rn_say = 0 ] && [ $rn_bad -gt 0 ] && return 0   # a mutant already caught: the rest need not run
  local envs=() rn_a="" rn_zip=ok
  while [ "$1" != -- ]; do
    case $1 in RN_A=*) rn_a=${1#RN_A=} ;; RN_ZIP=*) rn_zip=${1#RN_ZIP=} ;; *) envs+=("$1") ;; esac
    shift
  done
  rm -rf "$tmp/rn"; mkdir -p "$tmp/rn/tmp/MSStore/TempUpload/abc"
  head -c 4096 /dev/urandom > "$tmp/rn/omriss-0.19.1.msix"; head -c 2048 /dev/urandom > "$tmp/rn/other.msix"
  python3 -I - "$tmp/rn" "$rn_zip" <<'PY'
import os, sys, zipfile
d, kind = sys.argv[1], sys.argv[2]
z = os.path.join(d, "tmp/MSStore/TempUpload/abc/Upload.zip")
msix = open(os.path.join(d, "omriss-0.19.1.msix"), "rb").read(); other = open(os.path.join(d, "other.msix"), "rb").read()
def make(path, name, data):
    with zipfile.ZipFile(path, "w") as f:
        f.writestr(name, data); f.writestr("Assets/logo.png", b"png")
if kind == "ok": make(z, "omriss-0.19.1.msix", msix)
elif kind == "other": make(z, "omriss-0.19.1.msix", other)
elif kind == "twice":
    with zipfile.ZipFile(z, "w") as f: f.writestr("omriss-0.19.1.msix", msix); f.writestr("x/omriss-0.19.1.msix", msix)
elif kind == "noentry": make(z, "something-else.msix", msix)
elif kind == "notzip": open(z, "wb").write(b"not a zip")
elif kind == "big":
    make(z, "omriss-0.19.1.msix", msix)
    with open(z, "ab") as f: f.truncate(257 * 1024 * 1024)
elif kind == "two":
    make(z, "omriss-0.19.1.msix", msix); os.makedirs(os.path.join(d, "tmp/MSStore/TempUpload/def")); make(os.path.join(d, "tmp/MSStore/TempUpload/def/Upload.zip"), "omriss-0.19.1.msix", msix)
PY
  [ "$rn_zip" != none ] || rm -rf "$tmp/rn/tmp/MSStore"
  : > "$tmp/rn/log"
  local a=${rn_a:-"$tmp/rn/omriss-0.19.1.msix 0.19.1"}
  # shellcheck disable=SC2086
  if env FAKE_DIR="$tmp/rn" MSSTORE="$tmp/fake-rn-msstore" CURL="$tmp/fake-rn-curl" TMP="$tmp/rn/tmp" STORE_PRODUCT_ID=9ABC \
       GITHUB_SERVER_URL=https://github.com GITHUB_REPOSITORY=acme/omriss STORE_POLL_SECONDS=2 STORE_POLL_DELAY=0 "${envs[@]}" \
       timeout 60 bash "${RN_UNDER:-$RN}" $a > "$tmp/rn/out" 2>&1; then got=pass; else got=fail; fi
  local good=1
  [ "$got" = "$want" ] || good=0
  [ -z "$words" ] || grep -qF -- "$words" "$tmp/rn/out" || good=0
  # the upload address is a credential: it is in no line but the runner's own mask command
  if grep -v '^::add-mask::' "$tmp/rn/out" | grep -qE 'SIGSECRET|store\.example/blob'; then good=0; echo "(the upload address was printed)"; fi
  if [ $good = 1 ]; then [ $rn_say = 1 ] && ok "$label"; else rn_bad=$((rn_bad + 1)); [ $rn_say = 1 ] && { fail "$label (wanted $want${words:+ saying '$words'}, got $got)"; cat "$tmp/rn/out"; }; fi
}
rn_no() { rn_ok "$1" "! grep -q '$2' \"\$tmp/rn/log\""; }
rn_cases() {
  # the whole sequence, once, in its order
  rn "two languages: the text is set, read back, uploaded, committed, and the Store is past CommitStarted" pass "the submission is in" --
  rn_ok "the CLI is asked, in this order: get, apps get, update, get, (upload), apps get, commit, get, get" \
    '[ "$(sed "s/^curl .*/curl/" "$tmp/rn/log")" = "$(printf "submission get 9ABC\napps get 9ABC\nsubmission update 9ABC -\nsubmission get 9ABC\ncurl\napps get 9ABC\nsubmission publish 9ABC\nsubmission get 9ABC\nsubmission get 9ABC")" ]'
  rn_ok "the update holds the text in both listings, and is pure ASCII" 'python3 -I - "$tmp/rn/update.json" "$RN_TEXT" <<PY
import json, sys
raw = open(sys.argv[1], "rb").read()
raw.decode("ascii")
d = json.loads(raw)
assert [l["BaseListing"]["ReleaseNotes"] for l in d["Listings"].values()] == [sys.argv[2]] * 2
PY'
  rn_ok "and nothing else in it changed (titles, descriptions, keywords, pricing, packages, the Japanese text)" 'python3 -I - "$tmp/rn/update.json" "$RN_TEXT" <<PY
import json, sys
new = json.load(open(sys.argv[1], encoding="ascii"))
for l in new["Listings"].values(): l["BaseListing"]["ReleaseNotes"] = "OLD"
want = {"Id": "1152921504", "Pricing": {"PriceId": "Free"},
        "Listings": {"en-us": {"BaseListing": {"Title": "omriss", "Description": "An editor", "ReleaseNotes": "OLD", "Keywords": ["a"], "Images": []}, "PlatformOverrides": {}},
                     "ja-jp": {"BaseListing": {"Title": "オムリス", "Description": "エディタ", "ReleaseNotes": "OLD"}}},
        "ApplicationPackages": [{"FileName": "omriss-0.19.1.msix", "FileStatus": "PendingUpload", "Id": None}],
        "FileUploadUrl": "https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030", "Status": "PendingCommit", "StatusDetails": {"Errors": []}}
assert new == want, new
PY'
  rn_ok "the upload is the CLI's own Upload.zip, byte for byte" 'cmp -s "$tmp/rn/uploaded.zip" "$tmp/rn/tmp/MSStore/TempUpload/abc/Upload.zip"'
  rn_ok "to the address of the draft, with its + as %2B, as a PUT of a block blob of application/zip, over https only" 'grep -qF "url = \"https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET%2Babc/def==&se=2030\"" "$tmp/rn/curl.cfg" && grep -qF "request = \"PUT\"" "$tmp/rn/curl.cfg" && grep -qF "x-ms-blob-type: BlockBlob" "$tmp/rn/curl.cfg" && grep -qF "Content-Type: application/zip" "$tmp/rn/curl.cfg" && grep -qF "x-ms-version: 2023-11-03" "$tmp/rn/curl.cfg" && grep -qF -- "--proto =https --proto-redir =https" "$tmp/rn/log"'
  rn_ok "and the address is not on curl's command line" '! grep -q "store.example" "$tmp/rn/log"'
  rn "one language: the same" pass "the submission is in" FAKE_KIND=one --
  rn "keys in another case: the same" pass "the submission is in" FAKE_KIND=lowercase --
  rn "a banner and CRLF lines around the answer: the same" pass "the submission is in" FAKE_BANNER="Loading [x]\r\n" --
  rn "the Store still says CommitStarted twice, then PreProcessing: it waits" pass "the submission is in" FAKE_STATUSES=CommitStarted,CommitStarted,PreProcessing --
  rn_ok "it asked three times" '[ "$(grep -c "^submission get" "$tmp/rn/log")" = 5 ]'
  for st in Certification Release Publishing PendingPublication Published; do
    rn "the status is $st straight away: in" pass "the submission is in" FAKE_STATUSES=$st --
  done
  rn "the runner's mask: the address is masked, and is printed nowhere else" pass "::add-mask::https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030" GITHUB_ACTIONS=true --
  rn_ok "and its signature on its own" 'grep -qF "::add-mask::SIGSECRET+abc/def==" "$tmp/rn/out"'
  # before anything is written
  rn "no listing: refused, and nothing is written" fail "no listing" FAKE_KIND=nolistings --
  rn_no "no update was made" '^submission update'; rn_no "no upload" '^curl'; rn_no "no commit" '^submission publish'
  rn "no Listings at all: refused" fail "no listing" FAKE_KIND=nolistingkey --
  rn "a listing without BaseListing: refused, and named" fail "'ja-jp' has no BaseListing" FAKE_KIND=nobase --
  rn_no "no update was made (BaseListing)" '^submission update'
  rn "no package in the draft: refused" fail "no package" FAKE_KIND=nopkg --
  rn_no "no update was made (package)" '^submission update'
  rn "nothing is pending: refused" fail "no submission is pending" FAKE_PENDING=none --
  rn "another submission is pending: refused, and says which" fail "OTHER" FAKE_PENDING=other --
  rn_no "no update was made (pending)" '^submission update'
  rn "msstore submission get refused: refused" fail "submission get was refused" FAKE_GET_RC=255 --
  rn "msstore submission get prints words: refused" fail "no JSON" FAKE_GET_RAW="Could not find the Application." --
  rn "msstore submission get prints -1 (its own failure, with exit 0): refused" fail "no JSON" FAKE_GET_RAW="-1" --
  rn "msstore submission get prints a list: refused" fail "not an object" FAKE_GET_RAW='[{"Id":"1"}]' --
  rn "msstore submission get prints an object with no Id: refused" fail "no Id" FAKE_GET_RAW='{"Title":"x"}' --
  # the write and the read-back
  rn "the update is refused: refused, and says so" fail "submission update was refused" FAKE_UPDATE_RC=255 --
  rn_no "no upload after a refused update" '^curl'; rn_no "no commit after a refused update" '^submission publish'
  rn "a refused update whose message holds the address: the address is not printed" fail "NOT committed" FAKE_UPDATE_RC=255 FAKE_ERR="Bad request: https://store.example/blob/up?sv=2023-11-03&sig=SIGSECRET+abc/def==&se=2030" GITHUB_ACTIONS=true --
  rn "a text that did not stay in one language: refused" fail "the listing 'ja-jp' does not read the text" FAKE_AFTER=drop_notes --
  rn_no "no upload (read-back)" '^curl'; rn_no "no commit (read-back)" '^submission publish'
  rn "a package changed by the update: refused" fail "ApplicationPackages is not as it was" FAKE_AFTER=pkg --
  rn_no "no commit (package)" '^submission publish'
  rn "the package gone after the update: refused" fail "no package" FAKE_AFTER=pkg_gone --
  rn "the Id changed by the update: refused" fail "the Id of the draft changed" FAKE_AFTER=id --
  rn "a listing renamed by the update: refused" fail "the listings changed" FAKE_AFTER=lang --
  rn "no upload address after the update: refused" fail "FileUploadUrl" FAKE_AFTER=url_none --
  rn "an upload address that is not https: refused" fail "FileUploadUrl" FAKE_AFTER=url_http --
  rn_no "no commit (address)" '^submission publish'
  # the zip the CLI left
  rn "no Upload.zip: refused before anything is written" fail "found 0 Upload.zip" RN_ZIP=none --
  rn_no "no read of the draft either" '^submission'
  rn "two Upload.zip: refused (it cannot tell which is ours)" fail "found 2 Upload.zip" RN_ZIP=two --
  rn "an Upload.zip that is not a zip: refused" fail "not a zip" RN_ZIP=notzip --
  rn "an Upload.zip with another package in it: refused" fail "not the package of this release" RN_ZIP=other --
  rn "an Upload.zip with the package twice: refused" fail "2 files named" RN_ZIP=twice --
  rn "an Upload.zip without the package: refused" fail "0 files named" RN_ZIP=noentry --
  [ "$(command -v truncate)" ] && rn "an Upload.zip over 256 MiB: refused" fail "over 256 MiB" RN_ZIP=big --
  # the upload
  rn "the upload fails: refused, nothing is committed" fail "upload of Upload.zip failed" FAKE_CURL_RC=22 FAKE_CURL_ERR="curl: (22) The requested URL returned error: 403" --
  rn_no "no commit after a failed upload" '^submission publish'
  rn "the upload is answered 200: refused" fail "answered 200, not 201" FAKE_CURL_CODE=200 --
  rn "the upload is answered 403: refused" fail "answered 403, not 201" FAKE_CURL_CODE=403 --
  rn_no "no commit after a bad answer" '^submission publish'
  # the commit
  rn "the submission is pending another Id at the commit: refused" fail "OTHER" FAKE_PENDING_LATE=other --
  rn_no "no commit when it is not ours" '^submission publish'
  rn "the commit is refused: refused, and says to look first" fail "may or may not have taken it" FAKE_COMMIT_RC=255 --
  # after the commit
  rn "the Store says CommitFailed: refused, as a failure" fail "::error::store-release-notes: the Store reports a failure: CommitFailed" FAKE_STATUSES=CommitStarted,CommitFailed --
  rn_ok "and says the submission IS committed, and not to rerun before looking" 'grep -q "The submission IS committed: look in Partner Center before anything is rerun" "$tmp/rn/out"'
  rn "the Store says PreProcessingFailed: refused" fail "::error::store-release-notes: the Store reports a failure: PreProcessingFailed" FAKE_STATUSES=PreProcessingFailed --
  rn "the Store says Canceled: refused" fail "::error::store-release-notes: the Store reports a failure: Canceled" FAKE_STATUSES=Canceled --
  rn "the Store says PreProcessing and has errors: refused, with the error" fail "::error::store-release-notes: the Store reports a failure: PreProcessing   error: InvalidState" FAKE_STATUSES=PreProcessing FAKE_STATUS_ERRORS='[{"Code":"InvalidState","Details":"no"}]' --
  rn "a status nobody knows: refused" fail "::error::store-release-notes: the Store reports a status this script does not know: Teleporting" FAKE_STATUSES=Teleporting --
  rn "still CommitStarted when the time is spent: refused" fail "still CommitStarted" FAKE_STATUSES=CommitStarted --
  rn "the Store shows another submission after the commit: refused" fail "no longer" FAKE_POLL_ID=OTHER --
  # what the text says
  for v in latest 0.19 v0.19.1 0.19.1-rc.1 "0.19.1;x"; do
    rn "the version '$v': refused" fail "is not X.Y.Z" RN_A="$tmp/rn/omriss-0.19.1.msix $v" --
  done
  rn_no "no read of the Store (version)" '^submission'
  rn "a server that is not https: refused" fail "not an https address" GITHUB_SERVER_URL=http://github.com --
  rn "a repository that is not owner/name: refused" fail "not owner/name" GITHUB_REPOSITORY='acme/omriss;x' --
  rn "no product ID: refused" fail "STORE_PRODUCT_ID" STORE_PRODUCT_ID= --
  rn "a package that is not there: refused" fail "is not there" RN_A="$tmp/rn/none.msix 0.19.1" --
  rn "no arguments: usage" fail "usage" RN_A=" " --
  # the file itself: four commands of the CLI, none of which deletes or reconfigures
  rn_ok "the script calls the CLI only to: apps get, submission get, submission update, submission publish" \
    '[ "$(grep -o "\"\$msstore\" [a-z]* [a-z]*" "${RN_UNDER:-$RN}" | sort -u | tr "\n" ";")" = "\"\$msstore\" apps get;\"\$msstore\" submission get;\"\$msstore\" submission publish;\"\$msstore\" submission update;" ]'
}
rn_cases
[ "$rn_bad" = 0 ] || fail "store-release-notes.sh: $rn_bad cases failed (above)"
rn_say=0
mutate_rn() { # LABEL PYTHON-EXPRESSION-ON-t
  python3 -I - "$2" > "$tmp/rn-mutant.sh" <<'MUT'
import sys
t = open("scripts/store-release-notes.sh", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then rn_say=1; fail "$1 (the mutation could not be made)"; rn_say=0; return; fi
  rn_bad=0; RN_UNDER="$tmp/rn-mutant.sh" rn_cases >/dev/null 2>&1; unset RN_UNDER
  if [ "$rn_bad" -gt 0 ]; then rn_say=1; ok "$1: caught ($rn_bad cases failed)"; rn_say=0; else rn_say=1; fail "$1: NOT caught"; rn_say=0; fi
}
mutate_rn "the text has no version" "t=t.replace('text=\"omriss \$version. Release','text=\"omriss . Release')"
mutate_rn "the text links to another page than the tag's Release" "t=t.replace('/releases/tag/\$version\"','/releases/latest\"')"
mutate_rn "the text is set in the first listing only" "t=t.replace('        b[rk or \"ReleaseNotes\"] = text\n','        b[rk or \"ReleaseNotes\"] = text\n        break\n')"
mutate_rn "a draft with no listing is let through" "t=t.replace('bail(4, \"the draft has no listing\")','return {}')"
mutate_rn "a listing without BaseListing is let through" "t=t.replace('            bail(5, \"the listing \\'%s\\' has no BaseListing\" % lang)','            continue')"
mutate_rn "a draft with no package is let through" "t=t.replace('if not isinstance(p, list) or not p:','if False:')"
mutate_rn "the read-back does not look at the text" "t=t.replace('        if n != text:','        if False:')"
mutate_rn "the read-back does not compare the packages" "t=t.replace('if packages(a) != packages(b):','if False:')"
mutate_rn "the read-back does not compare the Id" "t=t.replace('if kget(a, \"id\")[1] != kget(b, \"id\")[1]:','if False:')"
mutate_rn "the read-back does not compare the listings" "t=t.replace('if set(la) != set(lb):','if False:')"
mutate_rn "the read-back is not made" "t=t.replace('py_ compare \"\$work/before\" \"\$work/after\" \"\$text\" 2> \"\$work/why\" || fail','true || fail')"
mutate_rn "a refused update goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"msstore submission update was refused','if false; then show \"\$work/err\"; fail \"msstore submission update was refused')"
mutate_rn "the update's own answer (it holds the address) is shown" "t=t.replace('fail \"msstore submission update was refused (\$rc)\"; fi\n','fail \"msstore submission update was refused (\$rc)\"; fi\ncat \"\$work/raw\"\n')"
mutate_rn "the CLI's messages are shown with the address in them" "t=t.replace('sed \\'s/\\\\r\$//\\' \"\$1\" | py_ redact \"\$masks\" >&2','sed \\'s/\\\\r\$//\\' \"\$1\" >&2')"
mutate_rn "the upload is not made" "t=t.replace('code=\$(printf \\'%s\\\\n\\' \"\$cfg\" | \"\$curl\" \"\${hdr[@]}\" 2> \"\$work/err\"); rc=\$?','code=201; rc=0')"
mutate_rn "a failed upload goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"the upload','if false; then show \"\$work/err\"; fail \"the upload')"
mutate_rn "any answer to the upload will do" "t=t.replace('[ \"\$code\" = 201 ] || fail','true || fail')"
mutate_rn "another file is uploaded than the CLI's zip" "t=t.replace('-T \"\$zip\"','-T \"\$msix\"')"
mutate_rn "the + in the address is sent as it is" "t=t.replace('u.replace(\"+\", \"%2B\")','u')"
mutate_rn "the blob is not said to be a block blob" "t=t.replace('header = \"x-ms-blob-type: BlockBlob\"\\\\n','')"
mutate_rn "the zip is not said to be a zip" "t=t.replace('header = \"Content-Type: application/zip\"\\\\n','')"
mutate_rn "the upload may leave https" "t=t.replace(\"--proto '=https' --proto-redir '=https' \",'')"
mutate_rn "the address is put on the command line" "t=t.replace('-T \"\$zip\" -K -)','-T \"\$zip\" \"\$(cat \"\$work/url\")\" -K -)')"
mutate_rn "the commit is made before the notes are written" "t=t.replace('echo \"The draft is submission \$id, the pending one, with its package.\"','echo \"The draft is submission \$id, the pending one, with its package.\"\n\"\$msstore\" submission publish \"\$id_app\" >/dev/null 2>&1')"
mutate_rn "it does not check that the draft is the pending submission at the start" "t=t.replace('pending_is \"\$id\"\necho \"The draft is','echo \"The draft is')"
mutate_rn "it does not check that the pending submission is still ours at the commit" "t=t.replace('pending_is \"\$id\"\n\"\$msstore\" submission publish','\"\$msstore\" submission publish')"
mutate_rn "a refused commit goes on" "t=t.replace('if [ \$rc -ne 0 ]; then show \"\$work/err\"; fail \"msstore submission publish','if false; then show \"\$work/err\"; fail \"msstore submission publish')"
mutate_rn "a failure after the commit says it was not committed" "t=t.replace('PHASE=late\n','')"
mutate_rn "a failed status goes on" "t=t.replace('    11) fail \"the Store reports a failure','    11) echo \"the Store reports a failure')"
mutate_rn "an unknown status goes on" "t=t.replace('    *) fail \"the Store reports a status this script does not know','    *) echo \"the Store reports a status this script does not know')"
mutate_rn "the Store's errors are not looked at" "t=t.replace('if isinstance(errs, list) and errs:','if False:')"
mutate_rn "a name ending in Failed is not a failure" "t=t.replace('st.endswith(\"Failed\") or ','')"
mutate_rn "CommitStarted counts as past CommitStarted" "t=t.replace('    if st in (\"CommitStarted\", \"PendingCommit\"):\n        sys.exit(10)','    if st in (\"CommitStarted\", \"PendingCommit\"):\n        sys.exit(0)')"
mutate_rn "there is no limit to the wait" "t=t.replace('[ \"\$SECONDS\" -lt \"\$deadline\" ] || fail','true || fail')"
mutate_rn "it does not look at which submission the Store shows after the commit" "t=t.replace('[ \"\$(py_ id \"\$work/now\")\" = \"\$id\" ] || fail','true || fail')"
mutate_rn "the address is not put on the runner's mask list" "t=t.replace('    for v in vals:\n                f.write','    for v in []:\n                f.write')"
mutate_rn "the runner is not asked to mask" "t=t.replace('[ \"\${GITHUB_ACTIONS:-}\" = true ] || return 0','return 0')"
mutate_rn "any version will do" "t=t.replace('[[ \$version =~ ^[0-9]+\\\\.[0-9]+\\\\.[0-9]+\$ ]] || fail','true || fail')"
mutate_rn "the server may be http" "t=t.replace('[[ \$server =~ ^https://[A-Za-z0-9.-]+\$ ]] || fail','true || fail')"
mutate_rn "the repository may be anything" "t=t.replace('[[ \$repo =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+\$ ]] || fail','true || fail')"
mutate_rn "the upload address may be http" "t=t.replace('re.fullmatch(r\"https://[^\\\\s\\\\\"\\\\\\\\]+\", u)','re.fullmatch(r\"[^\\\\s\\\\\"\\\\\\\\]+\", u)')"
mutate_rn "another package in the zip is let through" "t=t.replace('    if hashlib.sha256(zf.read(hits[0])).hexdigest() != want:','    if False:')"
mutate_rn "two zips are let through" "t=t.replace('[ \${#zips[@]} -eq 1 ] || fail','[ \${#zips[@]} -ge 1 ] || fail')"
mutate_rn "a zip over the size of one request is let through" "t=t.replace('> 256 * 1024 * 1024:','> 256 * 1024 * 1024 * 1024:')"
mutate_rn "the script asks the CLI for something else" "t=t.replace('\"\$msstore\" apps get \"\$id_app\" > \"\$work/raw\"','\"\$msstore\" apps list \"\$id_app\" > \"\$work/raw\"')"
mutate_rn "the JSON is written back with its non-ASCII characters" "t=t.replace('json.dumps(obj, ensure_ascii=True','json.dumps(obj, ensure_ascii=False')"
mutate_rn "keys are read with their case" "t=t.replace('if str(k).lower() == name:','if str(k) == name:')"
rn_say=1

echo "-- publish-crates.sh: crates.io's answer faked, both cases (RFC-091 §5)"
P=scripts/publish-crates.sh
bash -n $P && ok "publish-crates.sh parses" || fail "publish-crates.sh does not parse"
printf '#!/bin/sh\nurl=$(for a in "$@"; do last=$a; done; echo $last)\necho "$url" >> "$FAKE_LOG"\ncase "$url" in *omriss-core*) printf "%%s" "$FAKE_CORE";; *omriss-ui*) printf "%%s" "$FAKE_UI";; esac\n' > "$tmp/fake-curl"
printf '#!/bin/sh\necho "cargo $*" >> "$FAKE_LOG"\n[ -n "${FAKE_CARGO_FAILS:-}" ] && [ "$3" = "$FAKE_CARGO_FAILS" ] && exit 1\nexit 0\n' > "$tmp/fake-cargo"
chmod +x "$tmp/fake-curl" "$tmp/fake-cargo"
published() { : > "$tmp/log"; env FAKE_LOG="$tmp/log" CURL="$tmp/fake-curl" CARGO="$tmp/fake-cargo" CRATES_API=https://crates.example/api/v1 "$@" > "$tmp/out" 2>&1; echo $? > "$tmp/rc"; }
published FAKE_CORE=200 FAKE_UI=200 bash $P 0.19.0
[ "$(cat "$tmp/rc")" = 0 ] && ! grep -q '^cargo' "$tmp/log" && ok "both present: both skipped, nothing published" || fail "both present: something was published, or it failed"
published FAKE_CORE=404 FAKE_UI=404 bash $P 0.19.0
[ "$(cat "$tmp/rc")" = 0 ] && [ "$(grep '^cargo' "$tmp/log")" = "$(printf 'cargo publish -p omriss-core --locked\ncargo publish -p omriss-ui --locked')" ] && ok "both absent: omriss-core, then omriss-ui, each with --locked" || { fail "both absent: wrong publishes"; cat "$tmp/log"; }
published FAKE_CORE=200 FAKE_UI=404 bash $P 0.19.0
[ "$(cat "$tmp/rc")" = 0 ] && [ "$(grep '^cargo' "$tmp/log")" = "cargo publish -p omriss-ui --locked" ] && ok "core present, ui absent (a rerun): only omriss-ui is published" || { fail "rerun: wrong publishes"; cat "$tmp/log"; }
published FAKE_CORE=404 FAKE_UI=404 FAKE_CARGO_FAILS=omriss-core bash $P 0.19.0
[ "$(cat "$tmp/rc")" != 0 ] && ! grep -q 'omriss-ui' <(grep '^cargo' "$tmp/log") && ok "omriss-core fails: omriss-ui is not attempted, and the run fails" || fail "omriss-core fails: it went on"
published FAKE_CORE=500 FAKE_UI=404 bash $P 0.19.0
[ "$(cat "$tmp/rc")" != 0 ] && ! grep -q '^cargo' "$tmp/log" && ok "crates.io says neither yes nor no: nothing is published on a guess" || fail "an unclear answer led to a publish"
published FAKE_CORE= FAKE_UI=404 bash $P 0.19.0
[ "$(cat "$tmp/rc")" != 0 ] && ! grep -q '^cargo' "$tmp/log" && ok "no answer at all: nothing is published" || fail "no answer led to a publish"
published FAKE_CORE=404 FAKE_UI=404 bash $P 0.19.0
grep -q 'crates.example/api/v1/crates/omriss-core/0.19.0$' "$tmp/log" && grep -q 'crates.example/api/v1/crates/omriss-ui/0.19.0$' "$tmp/log" && ok "it asks about each crate at the version it is given" || fail "it asks about the wrong crate or version"
published FAKE_CORE=404 FAKE_UI=404 bash $P
[ "$(cat "$tmp/rc")" != 0 ] && ok "no version: refused" || fail "no version was accepted"

echo "-- the published crates' minimum Rust is built, and the app's is its own (RFC-089 §9.2)"
ci=.github/workflows/ci.yml
ci_has() { python3 -I - "$1" "$2" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
m = re.search(r"^  msrv:\n(.*?)(?=^  [a-z-]+:\n|\Z)", text, re.M | re.S)
sys.exit(0 if m and re.search(r"^        run: bash scripts/check-msrv\.sh$", m.group(1), re.M) else 1)
PY
}
ci_has "$ci" x && ok "ci.yml has an msrv job that runs scripts/check-msrv.sh" || fail "ci.yml has no msrv job running scripts/check-msrv.sh"
sed 's|run: bash scripts/check-msrv.sh|run: echo skipped|' "$ci" > "$tmp/ci-mutant.yml"
ci_has "$tmp/ci-mutant.yml" x && fail "msrv job that runs nothing: NOT caught" || ok "msrv job that runs nothing: caught"
tr -d '\r' < crates/app/Cargo.toml | grep -q '^rust-version *= *"1\.92"$' && ok "the app crate declares 1.92 (rfd 0.18 needs it)" || fail "the app crate does not declare 1.92"
for c in core ui; do grep -q '^rust-version.workspace *= *true' crates/$c/Cargo.toml && ok "omriss-$c takes the workspace's minimum Rust" || fail "omriss-$c has a minimum Rust of its own"; done
tr -d '\r' < Cargo.toml | grep -q '^rust-version *= *"1\.88"$' && ok "the workspace's minimum is 1.88" || fail "the workspace's minimum is not 1.88"
! grep -q 'RUSTSEC-2026-037[012]' deny.toml && ok "the three zbus ignores are gone from deny.toml" || fail "a zbus ignore is still in deny.toml"
! grep -qE '^name = "(zbus|zvariant|zbus_names|zvariant_derive)"$' Cargo.lock && ok "Cargo.lock has no zbus 5 line" || fail "Cargo.lock still has zbus"

[ "$fails" -eq 0 ] && { echo "all release-facts tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }
