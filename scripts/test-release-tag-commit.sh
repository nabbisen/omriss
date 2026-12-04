#!/usr/bin/env bash
# Tests for scripts/release-tag-commit.sh: the two edits of the tag commit, and its refusals.
# No network, and nothing in the repository is changed (it works on copies).
#
#   scripts/test-release-tag-commit.sh
set -uo pipefail
cd "$(dirname "$0")/.."
repo=$PWD

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fails=0
ok()   { echo "ok    $1"; }
fail() { echo "FAIL  $1"; fails=$((fails + 1)); }

# The versions come from the files, so the test means the same at every release (RFC-089 §9.1.7):
# the workspace's, which the next tag commit (or the last) is for, and the newest dated CHANGELOG
# heading. When they are the same, the real files have had that version's tag commit.
version=$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)
newest=$(grep -m1 -E '^## \[[0-9]+\.[0-9]+\.[0-9]+\] - ' CHANGELOG.md | sed 's/^## \[\([^]]*\)\].*/\1/')
[ -n "$version" ] && [ -n "$newest" ] || { echo "FAIL  no workspace version or no dated CHANGELOG heading"; exit 1; }
IFS=. read -r major minor _ <<< "$version"
other="$major.$((minor + 1)).0"   # a version that is not Cargo.toml's
date=2026-12-04                    # any real date: the script is told it, and writes it
v=${version//./\\.}                # for sed patterns
if [ "$newest" = "$version" ]; then state="after $version's tag commit"; else state="before $version's tag commit (newest dated: $newest)"; fi
echo "-- the files are $state"

# A fresh set of copies in $tmp/w: the real CHANGELOG and metainfo, put into the state just BEFORE
# $version's tag commit, and a Cargo.toml saying $version.
fresh() {
  rm -rf "$tmp/w"; mkdir -p "$tmp/w"
  cp CHANGELOG.md "$tmp/w/CHANGELOG.md"
  cp packaging/linux/io.github.nabbisen.omriss.metainfo.xml "$tmp/w/metainfo.xml"
  # After the tag commit the real files are already dated: drop the heading (and its blank line)
  # and the metainfo release, which leaves the real entries under [Unreleased]. Before it, these
  # change nothing.
  sed -i "/^## \[$v\] - [0-9-]*$/{N;d}" "$tmp/w/CHANGELOG.md"
  sed -i "/^    <release version=\"$v\" /d" "$tmp/w/metainfo.xml"
  # Right after a version bump [Unreleased] can be empty; the edit needs something to release.
  CHANGELOG_FILE=$tmp/w/CHANGELOG.md bash scripts/changelog-section.sh --unreleased >/dev/null 2>&1 \
    || sed -i 's/^## \[Unreleased\]$/&\n\n- A test entry./' "$tmp/w/CHANGELOG.md"
  printf '[workspace.package]\nversion = "%s"\n' "$version" > "$tmp/w/Cargo.toml"
}
run() { # args: version date; runs the script against $tmp/w, output to $tmp/out
  CARGO_TOML_FILE=$tmp/w/Cargo.toml CHANGELOG_FILE=$tmp/w/CHANGELOG.md METAINFO_FILE=$tmp/w/metainfo.xml \
    bash "${SCRIPT:-scripts/release-tag-commit.sh}" "$@" > "$tmp/out" 2>&1
}
same() { cmp -s "$1" "$2"; }

echo "-- the edit"
fresh
cp "$tmp/w/CHANGELOG.md" "$tmp/changelog.before"; cp "$tmp/w/metainfo.xml" "$tmp/metainfo.before"
before_notes=$(CHANGELOG_FILE=$tmp/changelog.before bash scripts/changelog-section.sh --unreleased)
if run "$version" "$date"; then ok "the real CHANGELOG and metainfo, $version dated $date"; else fail "the happy path failed"; cat "$tmp/out"; fi
if grep -qx "## \[$v\] - $date" "$tmp/w/CHANGELOG.md"; then ok "the CHANGELOG has the dated heading"; else fail "no dated heading"; fi
after_notes=$(CHANGELOG_FILE=$tmp/w/CHANGELOG.md bash scripts/changelog-section.sh "$version")
[ "$after_notes" = "$before_notes" ] && ok "the entries under the dated heading are exactly the old [Unreleased] entries" || fail "the notes changed"
if ! CHANGELOG_FILE=$tmp/w/CHANGELOG.md bash scripts/changelog-section.sh --unreleased >/dev/null 2>&1; then ok "[Unreleased] is empty afterwards"; else fail "[Unreleased] still has entries"; fi
[ "$(grep -c '^## \[Unreleased\]$' "$tmp/w/CHANGELOG.md")" = 1 ] && ok "[Unreleased] is still there, once" || fail "[Unreleased] is missing or doubled"
changed=$(diff "$tmp/changelog.before" "$tmp/w/CHANGELOG.md" | grep -c '^[<>]')
[ "$changed" = 2 ] && ok "the CHANGELOG diff is two added lines (a blank and the heading)" || fail "the CHANGELOG diff is $changed lines"
grep -qx "    <release version=\"$v\" date=\"$date\"/>" "$tmp/w/metainfo.xml" && ok "the metainfo has the release, with the same date" || fail "no metainfo release"
first=$(grep -A1 '^  <releases>$' "$tmp/w/metainfo.xml" | tail -1)
[ "$first" = "    <release version=\"$version\" date=\"$date\"/>" ] && ok "the new release is the first, newest first" || fail "not the first release: $first"
[ "$(diff "$tmp/metainfo.before" "$tmp/w/metainfo.xml" | grep -c '^[<>]')" = 1 ] && ok "the metainfo diff is one added line" || fail "the metainfo diff is not one line"
if (unset RELEASE_DRY_RUN; CHANGELOG_FILE=$tmp/w/CHANGELOG.md METAINFO_FILE=$tmp/w/metainfo.xml bash scripts/release-facts.sh changelog "$version" \
    && CHANGELOG_FILE=$tmp/w/CHANGELOG.md METAINFO_FILE=$tmp/w/metainfo.xml bash scripts/release-facts.sh metainfo "$version") >/dev/null 2>&1; then
  ok "release-facts.sh passes in real mode afterwards, as verify and the tarball script will run it"
else fail "release-facts.sh does not pass afterwards"; fi

echo "-- it refuses to run twice"
cp "$tmp/w/CHANGELOG.md" "$tmp/c1"; cp "$tmp/w/metainfo.xml" "$tmp/m1"
if run "$version" "$date"; then fail "a second run was accepted"; else ok "a second run is refused"; fi
same "$tmp/w/CHANGELOG.md" "$tmp/c1" && same "$tmp/w/metainfo.xml" "$tmp/m1" && ok "and changes nothing" || fail "the second run changed a file"
if run "$version" 2027-01-01; then fail "a second run with another date was accepted"; else ok "another date does not get round it"; fi

echo "-- the refusals, each changing nothing"
refuse() { # label, then run's args
  local label=$1; shift
  fresh; cp "$tmp/w/CHANGELOG.md" "$tmp/c0"; cp "$tmp/w/metainfo.xml" "$tmp/m0"
  if run "$@"; then fail "$label: accepted"; else
    if same "$tmp/w/CHANGELOG.md" "$tmp/c0" && same "$tmp/w/metainfo.xml" "$tmp/m0"; then ok "$label"; else fail "$label: refused, but a file changed"; fi
  fi
}
refuse "a version that is not Cargo.toml's" "$other" "$date"
refuse "a version that is not X.Y.Z" "v$version" "$date"
refuse "a date that is not YYYY-MM-DD" "$version" 04-12-2026
refuse "a month 13" "$version" 2026-13-01
refuse "a 30th of February" "$version" 2026-02-30
refuse "a word for a date" "$version" tomorrow
fresh; printf '# Changelog\n\n## [Unreleased]\n\n## [0.0.1] - 2020-01-01\n\n- Old.\n' > "$tmp/w/CHANGELOG.md"
cp "$tmp/w/CHANGELOG.md" "$tmp/c0"; cp "$tmp/w/metainfo.xml" "$tmp/m0"
if run "$version" "$date"; then fail "an empty [Unreleased]: accepted"; elif same "$tmp/w/CHANGELOG.md" "$tmp/c0" && same "$tmp/w/metainfo.xml" "$tmp/m0"; then ok "an empty [Unreleased] (nothing to release)"; else fail "empty: a file changed"; fi
fresh; sed -i "s/^## \[Unreleased\]$/## [$version] - $date/" "$tmp/w/CHANGELOG.md"
cp "$tmp/w/metainfo.xml" "$tmp/m0"
if run "$version" "$date"; then fail "a half-made tag commit (dated CHANGELOG only): accepted"; elif same "$tmp/w/metainfo.xml" "$tmp/m0"; then ok "a half-made tag commit (the CHANGELOG already dated) is refused, not finished silently"; else fail "half: a file changed"; fi
fresh; sed -i '/<releases>/d' "$tmp/w/metainfo.xml"; cp "$tmp/w/CHANGELOG.md" "$tmp/c0"
if run "$version" "$date"; then fail "no <releases> block: accepted"; elif same "$tmp/w/CHANGELOG.md" "$tmp/c0"; then ok "a metainfo with no <releases> block (the CHANGELOG is left alone)"; else fail "no releases: the CHANGELOG changed"; fi

echo "-- it checks its own work and puts the files back"
# A copy of the script in a scratch tree whose metainfo edit does nothing: release-facts.sh must then fail,
# and both files must be restored.
rm -rf "$tmp/mut"; mkdir -p "$tmp/mut/scripts"
cp scripts/release-facts.sh scripts/changelog-section.sh "$tmp/mut/scripts/"
python3 -I - scripts/release-tag-commit.sh "$tmp/mut/scripts/release-tag-commit.sh" <<'PY'
import sys
s = open(sys.argv[1]).read()
old = '$0 == "  <releases>" { printf "    <release version=\\"%s\\" date=\\"%s\\"/>\\n", v, d }'
assert s.count(old) == 1
open(sys.argv[2], "w").write(s.replace(old, "").replace('"$tmp/metainfo.new"', '"$tmp/metainfo.new"'))
PY
fresh; cp "$tmp/w/CHANGELOG.md" "$tmp/c0"; cp "$tmp/w/metainfo.xml" "$tmp/m0"
if SCRIPT=$tmp/mut/scripts/release-tag-commit.sh run "$version" "$date"; then fail "a script that did not write the metainfo passed its own check"
elif same "$tmp/w/CHANGELOG.md" "$tmp/c0" && same "$tmp/w/metainfo.xml" "$tmp/m0"; then ok "its own check fails, and both files are put back"
else fail "the files were not put back"; fi
grep -q "put back" "$tmp/out" && ok "and it says so" || fail "it did not say so"

echo "-- it never stages, commits or tags"
grep -E 'git (add|commit|tag|push)' scripts/release-tag-commit.sh | grep -v '^#' | grep -v 'echo\|die' >/dev/null && fail "the script runs a git write" || ok "no git add, commit, tag or push in the script"

[ "$fails" -eq 0 ] && { echo "all release-tag-commit tests passed"; exit 0; } || { echo "$fails FAILED"; exit 1; }
