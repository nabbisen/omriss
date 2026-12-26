#!/usr/bin/env bash
# RFC-074 §5.2, §10.2: cargo-sources.json, generated from Cargo.lock and nothing else.
#
#   scripts/flatpak-sources.sh [OUTPUT]      (default: packaging/flatpak/cargo-sources.json)
#
# The generator is flatpak-builder-tools' `flatpak-cargo-generator.py`, at a pinned commit and a pinned checksum, run
# from a throwaway virtual environment whose packages are pinned by hash (scripts/flatpak-generator-requirements.txt). Its folder is its own: nothing downloaded is run from
# the repository.
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-packaging/flatpak/cargo-sources.json}
commit=9d86d336a39b9af38b86f114b6ce5820fe260f91
sha256=0a2db6be87d75910facef28ab46d4d6460802e8419ab850d0caa6a364d26b380
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/generator"
# raw.githubusercontent.com answered 503 three times on 2026-12-26 (RFC-074 §26): the download is retried, ten seconds apart. Whatever
# arrives is checked against the pinned SHA-256 below before anything runs, so a retry cannot let other bytes through.
curl --proto '=https' --retry 5 --retry-all-errors --retry-delay 10 -fsSL -o "$work/generator/flatpak-cargo-generator.py" \
  "https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/$commit/cargo/flatpak-cargo-generator.py"
echo "$sha256  $work/generator/flatpak-cargo-generator.py" | sha256sum --check --status \
  || { echo "flatpak-sources: the generator is not the one pinned ($commit)" >&2; exit 1; }
python3 -m venv "$work/venv"
# Every package is a file whose SHA-256 is written down (RFC-074 §16): pip refuses anything else, and builds nothing.
"$work/venv/bin/pip" install --quiet --require-hashes --only-binary=:all: -r scripts/flatpak-generator-requirements.txt
"$work/venv/bin/python" -I "$work/generator/flatpak-cargo-generator.py" Cargo.lock -o "$out"
echo "flatpak-sources: $out from Cargo.lock ($(python3 -I -c 'import json,sys;print(len(json.load(open(sys.argv[1]))))' "$out") sources)"
