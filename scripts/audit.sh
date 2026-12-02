#!/usr/bin/env bash
# `cargo audit`, held to the same policy as `cargo deny` (RFC-089 §3, §4.3).
#
# cargo-audit reads the same RustSec database but on its own, and by default lets warnings
# (unmaintained, unsound, yanked) pass. Here a warning fails, as in deny.toml, and the ignores are
# deny.toml's own: read from `[advisories] ignore`, where each carries its reason, so the two tools
# can never disagree about what has been decided and nothing is silenced in a second place.
#
#   scripts/audit.sh [deny.toml]
#
# Needs cargo-audit (CI installs a pinned version) and python3 with tomllib.
set -euo pipefail
cd "$(dirname "$0")/.."

config=${1:-deny.toml}
ignores=$(python3 -I - "$config" <<'PY'
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    ignore = tomllib.load(f).get("advisories", {}).get("ignore", [])
for entry in ignore:
    # A bare id has no reason; the policy guard refuses it, so only table entries count here.
    if isinstance(entry, dict) and "id" in entry:
        print(entry["id"])
PY
)
args=()
for id in $ignores; do args+=(--ignore "$id"); done
echo "cargo audit --deny warnings, ignoring the $(( ${#args[@]} / 2 )) advisories that $config records with a reason"
exec cargo audit --deny warnings "${args[@]}"
