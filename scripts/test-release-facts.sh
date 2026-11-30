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

echo "-- the tarball script uses it, and the workflow passes the input"
grep -q 'scripts/release-facts.sh metainfo' scripts/build-linux-tarball.sh && ok "build-linux-tarball.sh checks the metainfo through release-facts.sh" || fail "build-linux-tarball.sh has its own check"
grep -q 'release-facts.sh changelog' .github/workflows/release.yml && ok "verify checks the CHANGELOG through release-facts.sh" || fail "verify has its own check"
[ "$(grep -c 'RELEASE_DRY_RUN: \${{ github.event.inputs.dry_run }}' .github/workflows/release.yml)" = 2 ] && ok "verify and the Linux job both pass the dry-run input" || fail "RELEASE_DRY_RUN is not passed to both jobs"

[ "$fails" -eq 0 ] && { echo "all release-facts tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }
