#!/usr/bin/env bash
# The two facts that belong to the release day (RFC-072 §11.1, 0.18.0 B.9), checked in one place:
#
#   scripts/release-facts.sh changelog X.Y.Z   the CHANGELOG has this release's notes
#   scripts/release-facts.sh metainfo  X.Y.Z   the AppStream metainfo lists this release
#
# Both are written in the tag commit: `## [Unreleased]` becomes `## [X.Y.Z] - DATE`, and the
# metainfo gets `<release version="X.Y.Z" date="DATE"/>`, with the same date. So a **real** run
# (a pushed tag, or a manual run with dry_run unticked) requires both and refuses without them.
#
# A **dry run** exists to rehearse the release before the tag, so it cannot require what only
# the tag commit writes. It rehearses everything else: `changelog` then requires `[Unreleased]`
# to be non-empty (the notes the tag will carry), and `metainfo` reports a missing entry as a
# notice, not an error. RELEASE_DRY_RUN=true says it is one (the workflow passes the input).
#
# CHANGELOG_FILE and METAINFO_FILE name other files, for the tests.
set -euo pipefail
cd "$(dirname "$0")/.."

what=${1:?changelog or metainfo}
version=${2:?version, X.Y.Z}
dry=false
[ "${RELEASE_DRY_RUN:-}" = "true" ] && dry=true
changelog=${CHANGELOG_FILE:-CHANGELOG.md}
metainfo=${METAINFO_FILE:-packaging/linux/io.github.nabbisen.omriss.metainfo.xml}

case "$what" in
  changelog)
    if [ "$dry" = true ]; then
      CHANGELOG_FILE=$changelog bash scripts/changelog-section.sh --unreleased > /dev/null
      echo "::notice::dry run: [Unreleased] has notes; the dated '## [$version] - DATE' section is written in the tag commit"
    else
      CHANGELOG_FILE=$changelog bash scripts/changelog-section.sh "$version" > /dev/null
    fi
    ;;
  metainfo)
    # The AppStream release list is how software centres show a version; a release without
    # its entry would ship a package that claims to be the previous one.
    if grep -q "<release version=\"$version\" date=\"[0-9-]*\"" "$metainfo"; then
      exit 0
    fi
    if [ "$dry" = true ]; then
      echo "::notice::dry run: $metainfo has no <release> for $version yet; it is added in the tag commit"
    else
      echo "release-facts: $metainfo has no <release> for $version (add it when the CHANGELOG heading gets its date)" >&2
      exit 1
    fi
    ;;
  *) echo "usage: release-facts.sh changelog|metainfo X.Y.Z" >&2; exit 2 ;;
esac
