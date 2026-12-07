#!/usr/bin/env bash
# The minimum Rust version the published crates declare is a tested fact (RFC-089 §9.2.2): build
# `omriss-core` and `omriss-ui` with exactly that toolchain, from the lock file. The app crate
# declares a higher one (rfd needs it) and is not published, so it is not part of this.
#
#   scripts/check-msrv.sh            the version is the workspace's `rust-version`
#   scripts/check-msrv.sh 1.85       another version, to see the check fail (the deliberate break)
set -euo pipefail
cd "$(dirname "$0")/.."

declared=$(grep -m1 '^rust-version' Cargo.toml | cut -d'"' -f2)
[ -n "$declared" ] || { echo "check-msrv: no rust-version in the workspace Cargo.toml" >&2; exit 1; }
version=${1:-$declared}

# The crates must not override the workspace's number with another one.
for c in crates/core crates/ui; do
  grep -q '^rust-version.workspace *= *true' "$c/Cargo.toml" \
    || { echo "check-msrv: $c does not take rust-version from the workspace" >&2; exit 1; }
done

rustup toolchain list | grep -q "^$version" || rustup toolchain install "$version" --profile minimal
echo "check-msrv: building omriss-core and omriss-ui with Rust $version (the workspace declares $declared)"
cargo "+$version" check -p omriss-core -p omriss-ui --locked
