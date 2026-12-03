#!/usr/bin/env bash
# The two edits the TAG COMMIT makes, and nothing else (RELEASE_CHECKLIST.md, RFC-072 §11.1):
#
#   scripts/release-tag-commit.sh X.Y.Z YYYY-MM-DD
#
#   1. CHANGELOG.md: `## [Unreleased]` keeps its place, empty, and the entries under it become
#      `## [X.Y.Z] - DATE`.
#   2. packaging/linux/io.github.nabbisen.omriss.metainfo.xml: `<release version="X.Y.Z" date="DATE"/>`
#      is added as the newest entry of <releases>, with the same date.
#
# It edits the two files and stops. It does not stage, commit or tag: the release day's person reads
# `git diff` and does that. It refuses
#   - a version that is not Cargo.toml's, or a date that is not a real YYYY-MM-DD;
#   - an empty [Unreleased] (nothing to release);
#   - to run twice: if the CHANGELOG already has a `## [X.Y.Z] - ...` heading or the metainfo already
#     lists X.Y.Z, it changes nothing and says so;
#   - to run over uncommitted edits in either file, so the diff is only this script's.
# And it checks its own work: `release-facts.sh changelog` and `metainfo` in REAL mode (not a dry run)
# must pass afterwards, or both files are put back as they were.
#
# CARGO_TOML_FILE, CHANGELOG_FILE and METAINFO_FILE name other files, for the tests.
set -euo pipefail
cd "$(dirname "$0")/.."

version=${1:?usage: release-tag-commit.sh X.Y.Z YYYY-MM-DD}
date=${2:?usage: release-tag-commit.sh X.Y.Z YYYY-MM-DD}
cargo_toml=${CARGO_TOML_FILE:-Cargo.toml}
changelog=${CHANGELOG_FILE:-CHANGELOG.md}
metainfo=${METAINFO_FILE:-packaging/linux/io.github.nabbisen.omriss.metainfo.xml}

die() { echo "release-tag-commit: $*" >&2; exit 1; }

[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "version must be X.Y.Z, not '$version'"
[[ "$date" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || die "date must be YYYY-MM-DD, not '$date'"
[ "$(date -d "$date" +%F 2>/dev/null || true)" = "$date" ] || die "'$date' is not a real date"

cargo_version=$(grep -m1 '^version = ' "$cargo_toml" | cut -d'"' -f2)
[ "$version" = "$cargo_version" ] || die "$version is not $cargo_toml's version ($cargo_version)"

# Twice: refuse before changing anything.
if grep -q "^## \[$version\] - " "$changelog"; then
  die "$changelog already has a '## [$version] - ...' heading: the tag commit is made. Nothing changed."
fi
if grep -q "<release version=\"$version\"" "$metainfo"; then
  die "$metainfo already lists $version: the tag commit is made. Nothing changed."
fi
grep -q '^## \[Unreleased\]$' "$changelog" || die "$changelog has no '## [Unreleased]' heading"
CHANGELOG_FILE=$changelog bash scripts/changelog-section.sh --unreleased > /dev/null \
  || die "[Unreleased] is empty: there is nothing to release"
grep -q '^  <releases>$' "$metainfo" || die "$metainfo has no <releases> block"

# Over uncommitted edits: only for the real files (a test's copies are not in git).
if [ "$changelog" = CHANGELOG.md ] && [ "$metainfo" = packaging/linux/io.github.nabbisen.omriss.metainfo.xml ]; then
  git diff --quiet HEAD -- "$changelog" "$metainfo" \
    || die "$changelog or $metainfo has uncommitted changes; commit or stash them first, so the diff is only this script's"
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp "$changelog" "$tmp/changelog.orig"
cp "$metainfo" "$tmp/metainfo.orig"
restore() { cp "$tmp/changelog.orig" "$changelog"; cp "$tmp/metainfo.orig" "$metainfo"; }

# 1. The CHANGELOG: an empty [Unreleased] stays, the entries get the dated heading.
awk -v v="$version" -v d="$date" '
  !done && $0 == "## [Unreleased]" { print; print ""; printf "## [%s] - %s\n", v, d; done = 1; next }
  { print }
' "$tmp/changelog.orig" > "$tmp/changelog.new"
cat "$tmp/changelog.new" > "$changelog"

# 2. The metainfo: the newest release first.
awk -v v="$version" -v d="$date" '
  { print }
  $0 == "  <releases>" { printf "    <release version=\"%s\" date=\"%s\"/>\n", v, d }
' "$tmp/metainfo.orig" > "$tmp/metainfo.new"
cat "$tmp/metainfo.new" > "$metainfo"

# Its own check, in REAL mode: what `verify` and the tarball script will require.
if ! (unset RELEASE_DRY_RUN; CHANGELOG_FILE=$changelog METAINFO_FILE=$metainfo bash scripts/release-facts.sh changelog "$version" \
      && CHANGELOG_FILE=$changelog METAINFO_FILE=$metainfo bash scripts/release-facts.sh metainfo "$version"); then
  restore
  die "release-facts.sh did not pass after the edit; both files are put back as they were"
fi

echo "release-tag-commit: $version dated $date."
echo "  $changelog: '## [Unreleased]' is empty, '## [$version] - $date' holds the entries."
echo "  $metainfo: <release version=\"$version\" date=\"$date\"/> added."
echo "Nothing is staged or committed. Read 'git diff', then commit and tag."
