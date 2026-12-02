#!/usr/bin/env bash
# RFC-089 §4.4: the licence policy's "never" cannot be undone by one line of deny.toml.
#
# omriss is Apache-2.0 and never takes GPL, LGPL or AGPL, in any version (RFC-089 §2). cargo-deny
# enforces the allow list; this enforces that the allow list, and every per-crate exception, never
# names such a licence. A dual-licensed crate ("MIT OR LGPL-2.1") passes without help: cargo-deny
# reads the expression and finds the allowed alternative, so the list never needs the L-word.
#
#   scripts/check-deny-policy.sh [deny.toml]     check the file (default: deny.toml)
#   scripts/check-deny-policy.sh --self-test     the check against files that must and must not trip it
set -euo pipefail
cd "$(dirname "$0")/.."

check() { # $1 = a deny.toml; prints what is wrong, exit 1 if anything is
  python3 -I - "$1" <<'PY'
import re, sys, tomllib

with open(sys.argv[1], "rb") as f:
    config = tomllib.load(f)

COPYLEFT = re.compile(r"(^|[^A-Za-z])(A|L)?GPL", re.IGNORECASE)
problems = []

licenses = config.get("licenses", {})
allow = licenses.get("allow", [])
if len(allow) < 10:
    problems.append(f"[licenses] allow has {len(allow)} entries: the list is missing or was emptied")
exceptions = [(e.get("crate", "?"), lic) for e in licenses.get("exceptions", []) for lic in e.get("allow", [])]
for lic in allow:
    if COPYLEFT.search(lic):
        problems.append(f"[licenses] allow names {lic!r}: GPL, LGPL and AGPL are never allowed (RFC-089 §2)")
for crate, lic in exceptions:
    if COPYLEFT.search(lic):
        problems.append(f"[licenses] exception for {crate} names {lic!r}: GPL, LGPL and AGPL are never allowed (RFC-089 §2)")
# Nothing about the policy may be switched off by this file.
if licenses.get("private", {}).get("ignore") is True:
    problems.append("[licenses.private] ignore = true: omriss's own crates are checked too")
if config.get("advisories", {}).get("yanked") not in ("deny",):
    problems.append('[advisories] yanked must be "deny" (RFC-089 §3)')
for key in ("unmaintained", "unsound"):
    if config.get("advisories", {}).get(key) != "all":
        problems.append(f'[advisories] {key} must be "all" (RFC-089 §3)')
for ignore in config.get("advisories", {}).get("ignore", []):
    if not isinstance(ignore, dict) or not str(ignore.get("reason", "")).strip():
        problems.append(f"[advisories] ignore {ignore!r} has no reason (RFC-089 §3)")
if problems:
    print("\n".join(problems))
    sys.exit(1)
print(f"{len(allow)} licences allowed, {len(exceptions)} exception(s), no copyleft; ignores all carry a reason")
PY
}

if [ "${1:-}" = --self-test ]; then
  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
  fails=0
  expect() { # label, want (pass|fail), file
    if check "$3" > "$tmp/out" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$2" ]; then echo "ok    $1"; else echo "FAIL  $1 (wanted $2, got $got)"; cat "$tmp/out"; fails=$((fails + 1)); fi
  }
  expect "the real deny.toml" pass deny.toml
  mutate() { python3 -I - "$1" "$2" "$3" "$4" <<'PY'
import sys
src, dst, old, new = sys.argv[1:5]
s = open(src).read()
assert s.count(old) == 1, (old, s.count(old))
open(dst, "w").write(s.replace(old, new))
PY
  }
  mutate deny.toml "$tmp/gpl.toml"  '    "MIT",
    "Apache-2.0",' '    "MIT",
    "GPL-3.0",
    "Apache-2.0",'
  expect "GPL-3.0 added to the allow list" fail "$tmp/gpl.toml"
  mutate deny.toml "$tmp/lgpl.toml" '    "ISC",' '    "ISC",
    "LGPL-2.1-or-later",'
  expect "LGPL-2.1-or-later added" fail "$tmp/lgpl.toml"
  mutate deny.toml "$tmp/agpl.toml" '    "Zlib",' '    "Zlib",
    "AGPL-3.0-only",'
  expect "AGPL-3.0-only added" fail "$tmp/agpl.toml"
  mutate deny.toml "$tmp/gplexc.toml" '{ crate = "libfuzzer-sys", allow = ["NCSA"] }' '{ crate = "libfuzzer-sys", allow = ["NCSA", "GPL-2.0-or-later"] }'
  expect "a GPL exception for one crate" fail "$tmp/gplexc.toml"
  mutate deny.toml "$tmp/lower.toml" '    "ISC",' '    "ISC",
    "lgpl-3.0",'
  expect "lower case is caught too" fail "$tmp/lower.toml"
  mutate deny.toml "$tmp/ok2.toml" '    "ISC",' '    "ISC",
    "BSD-3-Clause-Clear",'
  expect "an unrelated permissive licence is not mistaken for copyleft" pass "$tmp/ok2.toml"
  mutate deny.toml "$tmp/noyank.toml" 'yanked = "deny"' 'yanked = "warn"'
  expect "yanked no longer denied" fail "$tmp/noyank.toml"
  mutate deny.toml "$tmp/nounsound.toml" 'unsound = "all"' 'unsound = "none"'
  expect "unsound no longer checked" fail "$tmp/nounsound.toml"
  mutate deny.toml "$tmp/private.toml" 'ignore = false' 'ignore = true'
  expect "omriss's own crates no longer checked" fail "$tmp/private.toml"
  python3 -I - deny.toml "$tmp/noreason.toml" <<'PY'
import re, sys
s = open(sys.argv[1]).read()
s = re.sub(r', reason = "[^\n]*" \},', ' },', s, count=1)
open(sys.argv[2], "w").write(s)
PY
  expect "an ignore without its reason" fail "$tmp/noreason.toml"
  printf '[licenses]\nallow = ["MIT"]\n' > "$tmp/empty.toml"
  expect "an emptied list is not vacuously fine" fail "$tmp/empty.toml"
  [ "$fails" -eq 0 ] && { echo "all deny-policy self-tests passed"; exit 0; } || { echo "$fails self-test(s) FAILED"; exit 1; }
fi
check "${1:-deny.toml}"
