#!/usr/bin/env bash
# The two facts that belong to the release day (RFC-072 §11.1, 0.18.0 B.9), checked in one place:
#
#   scripts/release-facts.sh changelog X.Y.Z   the CHANGELOG has this release's notes
#   scripts/release-facts.sh metainfo  X.Y.Z   the AppStream metainfo lists this release
#
# Both are written in the tag commit: `## [Unreleased]` becomes `## [X.Y.Z] - DATE`, and the
# metainfo gets `<release version="X.Y.Z" date="DATE"/>`, with the same date. So a **real** run
# (a pushed tag; every manual run is a dry run, RFC-091 §8.2) requires both and refuses without them.
#
# A **dry run** exists to rehearse the release before the tag, so it cannot require what only
# the tag commit writes. It rehearses everything else: `changelog` then requires `[Unreleased]`
# to be non-empty (the notes the tag will carry), and `metainfo` reports a missing entry as a
# notice, not an error. RELEASE_DRY_RUN=true says it is one (the workflow derives it from the event: only a pushed tag is a real run).
#
# **A dry run of a tag that exists** (RFC-091 PR 3) rehearses a release that has been written: that
# tag's commit has its dated section and its metainfo entry. So when RELEASE_REF is a bare X.Y.Z
# that is an existing tag, and the tree being checked is that tag's commit, both are checked as
# strictly as a real run does, and `[Unreleased]` is not asked for notes (it is empty right after a
# release). A dry run of anything else, a branch above all, is as before. The workflow passes the
# ref it was asked about as RELEASE_REF.
#
# And the third (RFC-074 §20.1.2), about the screenshots the store listing shows:
#
#   scripts/release-facts.sh pin       X.Y.Z   every `<image>` of the metainfo names THIS release, not a branch:
#                                              https://raw.githubusercontent.com/nabbisen/omriss/X.Y.Z/docs/assets/FILE,
#                                              and FILE is in the tree being checked (the tag's). A listing then never
#                                              shows a newer interface than the one it installs. Like the metainfo's
#                                              `<release>`, it is set in the tag commit: a real run refuses without it, a dry
#                                              run of a branch says what is not pinned yet, in a notice.
#
# And one fact about a package, the same in a dry run and a real one (RFC-089 §9.1):
#
#   scripts/release-facts.sh package DIR       DIR, the folder about to be packed (the tarball's,
#                                              or the MSIX staging folder), holds omriss's LICENSE
#                                              and THIRD-PARTY-LICENSES.md as the repository has them,
#                                              and the standard library's COPYRIGHT-library.html as
#                                              the toolchain here has it, which is the one that built
#                                              the binary (RFC-089 §9.4)
#
# And one about the toolchain, in a dry run and a real one alike (RFC-089 §9.6):
#
#   scripts/release-facts.sh toolchain "rustc 1.100.1 (...)"
#                                              this machine's `rustc --version` is exactly that. The
#                                              `verify` job checks the standard library's notices with
#                                              a toolchain and says which; each job that builds
#                                              calls this with it, so nothing ships built with
#                                              a toolchain the check has not seen
#
# CHANGELOG_FILE, METAINFO_FILE and STD_NOTICES_FILE name other files, for the tests (GIT_DIR names another
# repository, for the tests of a tag); RUSTC names
# another `rustc`.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)

what=${1:?changelog, metainfo, pin, package or toolchain}
version=${2:-}
[ -n "$version" ] || { echo "release-facts: $what needs its argument: X.Y.Z, the folder, or the rustc --version to match (an empty one is never a match)" >&2; exit 2; }
# Resolve the folder before leaving the caller's directory.
[ "$what" != package ] || dir=$(cd "$version" && pwd)
cd "$repo"
dry=false
[ "${RELEASE_DRY_RUN:-}" = "true" ] && dry=true
if [ "$dry" = true ] && [[ "${RELEASE_REF:-}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  tagged=$(git rev-parse -q --verify "refs/tags/$RELEASE_REF^{commit}" 2>/dev/null || true)
  if [ -n "$tagged" ] && [ "$tagged" = "$(git rev-parse HEAD 2>/dev/null || true)" ]; then
    dry=false
    echo "::notice::dry run of the released tag $RELEASE_REF: its dated section and metainfo entry are checked as in a real run"
  fi
fi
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
  pin)
    prefix="https://raw.githubusercontent.com/nabbisen/omriss/$version/docs/assets/"
    problems=()
    images=()
    while IFS= read -r url; do images+=("${url%$'\r'}"); done < <(sed -n 's|.*<image[^>]*>\([^<]*\)</image>.*|\1|p' "$metainfo")
    [ "${#images[@]}" -gt 0 ] || problems+=("$metainfo has no <image>")
    for url in ${images[@]+"${images[@]}"}; do
      case "$url" in
        "$prefix"*)
          file=${url#"$prefix"}
          # A file name, and nothing that leaves docs/assets or adds a query.
          if [[ ! "$file" =~ ^[A-Za-z0-9._-]+$ || "$file" == .* ]]; then
            problems+=("$url: '$file' is not a file name in docs/assets")
          elif ! git cat-file -e "HEAD:docs/assets/$file" 2>/dev/null; then
            problems+=("$url: docs/assets/$file is not in this tree")
          fi ;;
        *) problems+=("$url does not name release $version (expected $prefix<file>)") ;;
      esac
    done
    [ "${#problems[@]}" -gt 0 ] || exit 0
    if [ "$dry" = true ]; then
      for p in "${problems[@]}"; do echo "::notice::dry run: $p; the screenshots are pinned to the tag in the tag commit"; done
    else
      for p in "${problems[@]}"; do echo "release-facts: $p" >&2; done
      echo "release-facts: pin the <image> URLs of $metainfo to $version when the CHANGELOG heading gets its date" >&2
      exit 1
    fi
    ;;
  package)
    missing=0
    for file in LICENSE THIRD-PARTY-LICENSES.md; do
      if ! cmp -s "$repo/$file" "$dir/$file"; then
        echo "release-facts: the package lacks $file, or its copy is not the repository's ($dir)" >&2
        missing=1
      fi
    done
    # The toolchain's own file, so it fits the standard library in this binary. (On Windows
    # the sysroot comes with backslashes.)
    std_notices=${STD_NOTICES_FILE:-$(rustc --print sysroot | tr '\\' '/')/share/doc/rust/COPYRIGHT-library.html}
    if [ ! -s "$std_notices" ]; then
      echo "release-facts: this toolchain has no COPYRIGHT-library.html ($std_notices)" >&2
      missing=1
    elif ! cmp -s "$std_notices" "$dir/COPYRIGHT-library.html"; then
      echo "release-facts: the package lacks COPYRIGHT-library.html, or its copy is not this toolchain's ($dir)" >&2
      missing=1
    fi
    exit "$missing"
    ;;
  toolchain)
    # $version is the toolchain `verify` checked. (`tr`: rustc on Windows may end its line with CR.)
    have=$("${RUSTC:-rustc}" --version | tr -d '\r')
    if [ "$have" != "$version" ]; then
      echo "release-facts: this job builds with '$have', and the standard library's notices were checked with '$version'." >&2
      echo "release-facts: Rust's stable moved between the two jobs. Run the whole workflow again." >&2
      exit 1
    fi
    echo "release-facts: built with the toolchain that was checked: $have"
    ;;
  *) echo "usage: release-facts.sh changelog|metainfo|pin X.Y.Z, package DIR, or toolchain 'rustc --version'" >&2; exit 2 ;;
esac
