#!/usr/bin/env bash
# RFC-088 §7: the page and Rust compute the same digest of a text area's value.
#
# `crates/components/src/input_ledger/digest.js` is the page's function, as installed. This
# runs it under node over `vectors.tsv` (ASCII, Japanese, emoji with surrogate pairs,
# CRLF-normalised text, quotes), and requires the digests the file records. The same file is
# read by `cargo test -p omriss-components` against the Rust function, so each side is held to
# the same numbers.
#
#   scripts/check-input-digest.sh              check
#   scripts/check-input-digest.sh --self-test  the check against a vector that must fail
set -euo pipefail
cd "$(dirname "$0")/.."
dir=crates/components/src/input_ledger

check() { # $1 = digest.js, $2 = vectors.tsv
  node - "$1" "$2" <<'JS'
const fs = require('fs');
const [js, tsv] = process.argv.slice(2);
const digest = new Function(fs.readFileSync(js, 'utf8') + '\nreturn omrissDigest;')();
let bad = 0, n = 0;
for (const line of fs.readFileSync(tsv, 'utf8').split('\n')) {
  if (!line) continue;
  const [name, literal, expected] = line.split('\t');
  const got = digest(JSON.parse(literal));
  n++;
  if (got !== expected) { console.error(`MISMATCH ${name}: page ${got}, recorded ${expected}`); bad++; }
}
if (n < 5) { console.error(`only ${n} vectors read`); process.exit(1); }
console.log(`${n} vectors, ${bad} mismatches`);
process.exit(bad ? 1 : 0);
JS
}

if [ "${1:-}" = --self-test ]; then
  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
  cp "$dir/digest.js" "$tmp/digest.js"
  # A page function that differs by one constant must be caught.
  sed -i 's/1597334677/1597334678/' "$tmp/digest.js"
  if check "$tmp/digest.js" "$dir/vectors.tsv" >/dev/null 2>&1; then
    echo "FAIL: a changed digest function was not caught"; exit 1
  fi
  echo "ok: a changed digest function is caught"
  exit 0
fi
check "$dir/digest.js" "$dir/vectors.tsv"
