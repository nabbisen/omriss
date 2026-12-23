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

echo "-- the tarball script uses it, and the workflow passes the input"
grep -q 'scripts/release-facts.sh metainfo' scripts/build-linux-tarball.sh && ok "build-linux-tarball.sh checks the metainfo through release-facts.sh" || fail "build-linux-tarball.sh has its own check"
grep -q 'release-facts.sh pin' .github/workflows/release.yml && ok "verify checks the screenshots' pin through release-facts.sh" || fail "verify does not check the pin"
grep -q 'release-facts.sh changelog' .github/workflows/release.yml && ok "verify checks the CHANGELOG through release-facts.sh" || fail "verify has its own check"
[ "$(grep -c 'RELEASE_DRY_RUN: \${{ github.event.inputs.dry_run }}' .github/workflows/release.yml)" = 2 ] && ok "verify and the Linux job both pass the dry-run input" || fail "RELEASE_DRY_RUN is not passed to both jobs"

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

echo "-- publishing after one click (RFC-091 §4): the wiring of release.yml"
cat > "$tmp/wiring-publishing.py" <<'WIRING'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
raw = text
text = re.sub(r"^\s*#.*\n", "", text, flags=re.M)   # comments say things the file does not do
jobs = {m.group(1): m.group(2) for m in re.finditer(r"^  ([a-z-]+):\n(.*?)(?=^  [a-z-]+:\n|\Z)", text.split("\njobs:\n", 1)[1], re.M | re.S)}
problems = []
def needs(job):
    m = re.search(r"^    needs: \[([^\]]*)\]$", jobs.get(job, ""), re.M)
    return {n.strip() for n in m.group(1).split(",")} if m else set()
def has(job, pattern, what):
    if not re.search(pattern, jobs.get(job, ""), re.M):
        problems.append(f"{job}: {what}")
def env_of(job):
    m = re.search(r"^    environment: (\S+)$", jobs.get(job, ""), re.M)
    return m.group(1) if m else None
for job in ("approve", "release", "crates", "publish"):
    if job not in jobs:
        problems.append(f"{job}: there is no such job")
if not problems:
    # approve waits for every check; the three that publish wait for approve
    for n in ("verify", "package", "linux", "windows-checks"):
        if n not in needs("approve"):
            problems.append(f"approve: does not wait for {n}")
    for job in ("release", "crates", "publish"):
        if "approve" not in needs(job):
            problems.append(f"{job}: does not need approve")
    # the order after the click: the GitHub Release, crates.io, the Store
    if "crates" not in needs("publish"):
        problems.append("publish: does not need crates (the Store comes last)")
    if "release" not in needs("crates"):
        problems.append("crates: does not need release (crates.io comes after the GitHub Release)")
    # a dry run reaches neither approve nor anything after it
    for job in ("approve", "release", "crates", "publish"):
        has(job, r"^    if: .*github\.event\.inputs\.dry_run != 'true'", "does not stop in a dry run")
    has("publish", r"^    if: .*vars\.STORE_PUBLISH == 'true'", "no longer runs only when STORE_PUBLISH is true")
    for job, body in jobs.items():
        for m in re.finditer(r"^    if: (.*)$", body, re.M):
            if re.search(r"\b(always|failure|cancelled)\(\)", m.group(1)):
                problems.append(f"{job}: its `if` can run after a skipped approve ({m.group(1)})")
    # one reviewer in one place: the click is `approve`'s; the others' environments hold secrets only
    if env_of("approve") != "release-approval":
        problems.append("approve: is not on the environment release-approval")
    users = [j for j in jobs if env_of(j) == "release-approval"]
    if users != ["approve"]:
        problems.append(f"release-approval is used by {users}, not by approve alone")
    for job, want in (("release", "github-release"), ("crates", "crates-io"), ("publish", "microsoft-store")):
        if env_of(job) != want:
            problems.append(f"{job}: is on environment {env_of(job)}, not {want}")
    for job in jobs:
        if env_of(job) and job not in ("approve", "release", "crates", "publish"):
            problems.append(f"{job}: has an environment of its own ({env_of(job)})")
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
python3 -I "$tmp/wiring-publishing.py" .github/workflows/release.yml > "$tmp/wiring.out" 2>&1 && ok "release.yml: approve, crates and the Store are wired as RFC-091 §4 says" || { fail "release.yml publishing is not wired"; cat "$tmp/wiring.out"; }

# Each mutation of the file must be caught. A mutation that changes nothing is a failure of the test.
mutate() { # LABEL PYTHON-EXPRESSION-ON-t
  python3 -I - "$2" > "$tmp/mutant.yml" <<'MUT'
import sys
t = open(".github/workflows/release.yml", encoding="utf-8").read()
before = t
exec(sys.argv[1])
if t == before:
    sys.stderr.write("the mutation changed nothing\n"); sys.exit(3)
sys.stdout.write(t)
MUT
  local rc=$?
  if [ $rc -ne 0 ]; then fail "$1 (the mutation could not be made)"; return; fi
  if python3 -I "$tmp/wiring-publishing.py" "$tmp/mutant.yml" >/dev/null 2>&1; then fail "$1: NOT caught"; else ok "$1: caught"; fi
}
mutate "approve stops waiting for the Windows checks" "t=t.replace('needs: [verify, package, linux, windows-checks]\n    if: \${{ github.event.inputs.dry_run != \'true\' }}\n    runs-on: ubuntu-latest\n    environment: release-approval','needs: [verify, package, linux]\n    if: \${{ github.event.inputs.dry_run != \'true\' }}\n    runs-on: ubuntu-latest\n    environment: release-approval')"
mutate "release stops needing approve" "t=t.replace('needs: [verify, package, linux, windows-checks, approve]','needs: [verify, package, linux, windows-checks]')"
mutate "crates stops needing approve" "t=t.replace('needs: [verify, approve, release]','needs: [verify, release]')"
mutate "crates stops waiting for the release" "t=t.replace('needs: [verify, approve, release]','needs: [verify, approve]')"
mutate "publish stops needing approve" "t=t.replace('needs: [verify, package, linux, release, approve, crates]','needs: [verify, package, linux, release, crates]')"
mutate "publish stops needing crates" "t=t.replace('needs: [verify, package, linux, release, approve, crates]','needs: [verify, package, linux, release, approve]')"
mutate "approve is on another environment" "t=t.replace('environment: release-approval','environment: github-release')"
mutate "the release is on the approval environment as well" "t=t.replace('environment: github-release','environment: release-approval')"
mutate "approve runs in a dry run" "i=t.index('  approve:'); t=t[:i]+t[i:].replace(\"    if: \${{ github.event.inputs.dry_run != 'true' }}\n\",'',1)"
mutate "crates runs in a dry run" "i=t.index('  crates:'); t=t[:i]+t[i:].replace(\"    if: \${{ github.event.inputs.dry_run != 'true' }}\n\",'',1)"
mutate "publish runs in a dry run" "t=t.replace(\" && github.event.inputs.dry_run != 'true' }}\n    # The five\",\" }}\n    # The five\")"
mutate "publish no longer needs STORE_PUBLISH" "t=t.replace(\"vars.STORE_PUBLISH == 'true' && \",'')"
mutate "a job runs even after a skipped approve" "t=t.replace(\"    if: \${{ github.event.inputs.dry_run != 'true' }}\n    runs-on: ubuntu-latest\n    environment: crates-io\",\"    if: \${{ always() }}\n    runs-on: ubuntu-latest\n    environment: crates-io\")"
mutate "the release job gets id-token: write" "t=t.replace('    environment: github-release\n    permissions:\n      contents: write','    environment: github-release\n    permissions:\n      contents: write\n      id-token: write')"
mutate "crates loses its id-token" "t=t.replace('      id-token: write\n','')"
mutate "the auth action is not pinned to a commit" "t=t.replace('crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1.0.6','crates-io-auth-action@v1')"
mutate "a crates.io token is stored as a secret" "t=t.replace('\${{ steps.auth.outputs.token }}','\${{ secrets.CARGO_REGISTRY_TOKEN }}')"
mutate "crates publishes from the dispatching ref, not the tag" "i=t.index('  crates:'); t=t[:i]+t[i:].replace('ref: \${{ github.event.inputs.tag || github.ref }}','ref: main',1)"
mutate "crates publishes by something else than the script" "t=t.replace('bash scripts/publish-crates.sh \"\$VERSION\"','cargo publish -p omriss-core')"
mutate "another job takes an environment of its own" "t=t.replace('  linux:\n    needs: verify\n','  linux:\n    needs: verify\n    environment: my-own\n')"
mutate "publish says it is deferred again" "t=t.replace('Switched on by the owner','Deferred by owner decision; switched on by the owner')"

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
grep -q '^rust-version *= *"1\.92"$' crates/app/Cargo.toml && ok "the app crate declares 1.92 (rfd 0.18 needs it)" || fail "the app crate does not declare 1.92"
for c in core ui; do grep -q '^rust-version.workspace *= *true' crates/$c/Cargo.toml && ok "omriss-$c takes the workspace's minimum Rust" || fail "omriss-$c has a minimum Rust of its own"; done
grep -q '^rust-version *= *"1\.88"$' Cargo.toml && ok "the workspace's minimum is 1.88" || fail "the workspace's minimum is not 1.88"
! grep -q 'RUSTSEC-2026-037[012]' deny.toml && ok "the three zbus ignores are gone from deny.toml" || fail "a zbus ignore is still in deny.toml"
! grep -qE '^name = "(zbus|zvariant|zbus_names|zvariant_derive)"$' Cargo.lock && ok "Cargo.lock has no zbus 5 line" || fail "Cargo.lock still has zbus"

[ "$fails" -eq 0 ] && { echo "all release-facts tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }
