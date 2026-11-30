#!/usr/bin/env bash
# Prints the CHANGELOG.md section of one release: the lines under
# "## [VERSION] - DATE", up to the next "## [" heading (RFC-072 §9.3: the notes of
# a GitHub Release). Fails if there is no such section, or it is empty, so a
# release cannot go out without its notes.
#
#   scripts/changelog-section.sh X.Y.Z
#   scripts/changelog-section.sh --unreleased   the notes the next tag will carry (a dry run)
#
# CHANGELOG_FILE names another file (the tests).
set -euo pipefail
cd "$(dirname "$0")/.."

file=${CHANGELOG_FILE:-CHANGELOG.md}
arg=${1:?version, X.Y.Z, or --unreleased}
if [ "$arg" = --unreleased ]; then
  heading="## [Unreleased]"
  what='"## [Unreleased]"'
else
  [[ "$arg" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "version must be X.Y.Z: $arg" >&2; exit 1; }
  heading="## [$arg] - "
  what="\"## [$arg] - DATE\""
fi

section=$(awk -v h="$heading" '
  index($0, h) == 1                { inside = 1; next }
  inside && /^## \[/               { exit }
  inside                           { print }
' "$file")

# Strip the blank lines around the body.
section=$(printf '%s\n' "$section" | sed -e :a -e '/^[[:space:]]*$/{$d;N;ba' -e '}' | sed '/./,$!d')
if [ -z "$section" ]; then
  echo "$file has no non-empty section headed $what" >&2
  echo "(entries live under [Unreleased] until the tag is cut; that heading becomes the dated one)" >&2
  exit 1
fi
printf '%s\n' "$section"
