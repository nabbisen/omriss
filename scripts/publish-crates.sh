#!/usr/bin/env bash
# Publishes omriss-core, then omriss-ui, to crates.io (RFC-091 §4.2), from the tree it runs in
# (the tag's), with --locked. Before each, it asks crates.io whether that version exists, and
# skips the crate if so: a rerun after a failure publishes only what is missing.
#
#   usage: publish-crates.sh VERSION
#
# CARGO_REGISTRY_TOKEN comes from the environment (the trusted-publishing action) and is never
# printed. CRATES_API and CARGO are for the test, which fakes crates.io's answer.
set -euo pipefail

version="${1:-}"
[ -n "$version" ] || { echo "usage: publish-crates.sh VERSION" >&2; exit 2; }
api="${CRATES_API:-https://crates.io/api/v1}"
cargo_cmd="${CARGO:-cargo}"
curl_cmd="${CURL:-curl}"

for crate in omriss-core omriss-ui; do
  # 200: crates.io has this version. 404: it has not. Anything else is not an answer: stop, and
  # publish nothing on a guess.
  code=$("$curl_cmd" --silent --output /dev/null --write-out '%{http_code}' \
         --user-agent "omriss-release-workflow" "$api/crates/$crate/$version" || true)
  case "$code" in
    200)
      echo "::notice::$crate $version is already on crates.io; skipped"
      ;;
    404)
      echo "Publishing $crate $version"
      "$cargo_cmd" publish -p "$crate" --locked
      ;;
    *)
      echo "::error::crates.io answered '$code' to the question whether $crate $version exists; nothing was published for it" >&2
      exit 1
      ;;
  esac
done
