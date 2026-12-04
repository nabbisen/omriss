#!/usr/bin/env bash
# RFC-089 §4.4: the licence policy's "never" cannot be undone by one line of deny.toml.
#
# omriss is Apache-2.0 and never takes GPL, LGPL or AGPL, in any version (RFC-089 §2). cargo-deny
# enforces the allow list; this enforces that the allow list, and every per-crate exception, never
# names such a licence. A dual-licensed crate ("MIT OR LGPL-2.1") passes without help: cargo-deny
# reads the expression and finds the allowed alternative, so the list never needs the L-word.
#
# And the policy is written once (RFC-089 §9.1): about.toml, which says what goes into
# THIRD-PARTY-LICENSES.md, accepts exactly deny.toml's allow list, in its order, and adds nothing for
# one crate.
#
#   scripts/check-deny-policy.sh [deny.toml [about.toml]]   check the files (defaults: those two)
#   scripts/check-deny-policy.sh --self-test     the check against files that must and must not trip it
set -euo pipefail
cd "$(dirname "$0")/.."

check() { # $1 = a deny.toml, $2 = an about.toml; prints what is wrong, exit 1 if anything is
  python3 -I - "$1" "${2:-about.toml}" <<'PY'
import re, sys, tomllib

with open(sys.argv[1], "rb") as f:
    config = tomllib.load(f)
with open(sys.argv[2], "rb") as f:
    about = tomllib.load(f)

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
accepted = about.get("accepted", [])
for lic in sorted(set(allow) - set(accepted)):
    problems.append(f"about.toml does not accept {lic!r}, which deny.toml allows (RFC-089 §9.1)")
for lic in sorted(set(accepted) - set(allow)):
    problems.append(f"about.toml accepts {lic!r}, which deny.toml does not allow (RFC-089 §9.1)")
if set(accepted) == set(allow) and accepted != allow:
    problems.append("about.toml's accepted list is not in deny.toml's order, which decides the licence the notices show")
for name, table in about.items():
    if isinstance(table, dict) and "accepted" in table:
        problems.append(f"about.toml accepts more for {name} alone: the licence policy is deny.toml's (RFC-089 §9.1)")
if problems:
    print("\n".join(problems))
    sys.exit(1)
print(f"{len(allow)} licences allowed, {len(exceptions)} exception(s), no copyleft; ignores all carry a reason")
PY
}

if [ "${1:-}" = --self-test ]; then
  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
  fails=0
  expect() { # label, want (pass|fail), deny.toml, [about.toml]
    if check "$3" "${4:-about.toml}" > "$tmp/out" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$2" ]; then echo "ok    $1"; else echo "FAIL  $1 (wanted $2, got $got)"; cat "$tmp/out"; fails=$((fails + 1)); fi
  }
  # ...and fail for the reason meant, not because the mutation also broke something else.
  says() { grep -q -- "$1" "$tmp/out" || { echo "FAIL  and it did not say '$1'"; cat "$tmp/out"; fails=$((fails + 1)); }; }
  expect "the real deny.toml and about.toml" pass deny.toml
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
  says "never allowed"
  mutate deny.toml "$tmp/lgpl.toml" '    "ISC",' '    "ISC",
    "LGPL-2.1-or-later",'
  expect "LGPL-2.1-or-later added" fail "$tmp/lgpl.toml"
  says "never allowed"
  mutate deny.toml "$tmp/agpl.toml" '    "Zlib",' '    "Zlib",
    "AGPL-3.0-only",'
  expect "AGPL-3.0-only added" fail "$tmp/agpl.toml"
  says "never allowed"
  mutate deny.toml "$tmp/gplexc.toml" '{ crate = "libfuzzer-sys", allow = ["NCSA"] }' '{ crate = "libfuzzer-sys", allow = ["NCSA", "GPL-2.0-or-later"] }'
  expect "a GPL exception for one crate" fail "$tmp/gplexc.toml"
  says "never allowed"
  mutate deny.toml "$tmp/lower.toml" '    "ISC",' '    "ISC",
    "lgpl-3.0",'
  expect "lower case is caught too" fail "$tmp/lower.toml"
  says "never allowed"
  mutate deny.toml "$tmp/ok2.toml" '    "ISC",' '    "ISC",
    "BSD-3-Clause-Clear",'
  mutate about.toml "$tmp/ok2-about.toml" '    "ISC",' '    "ISC",
    "BSD-3-Clause-Clear",'
  expect "an unrelated permissive licence in both is not mistaken for copyleft" pass "$tmp/ok2.toml" "$tmp/ok2-about.toml"
  expect "a licence added to deny.toml only" fail "$tmp/ok2.toml"
  says "does not accept"
  expect "a licence added to about.toml only" fail deny.toml "$tmp/ok2-about.toml"
  says "which deny.toml does not allow"
  mutate about.toml "$tmp/less.toml" '    "ISC",
' ''
  expect "a licence missing from about.toml" fail deny.toml "$tmp/less.toml"
  says "does not accept 'ISC'"
  mutate about.toml "$tmp/order.toml" '    "MIT",
    "Apache-2.0",' '    "Apache-2.0",
    "MIT",'
  expect "about.toml in another order" fail deny.toml "$tmp/order.toml"
  says "not in deny.toml's order"
  mutate about.toml "$tmp/percrate.toml" '[dunce.clarify]' '[dunce]
accepted = ["NCSA"]

[dunce.clarify]'
  expect "about.toml accepting more for one crate" fail deny.toml "$tmp/percrate.toml"
  says "for dunce alone"
  mutate deny.toml "$tmp/noyank.toml" 'yanked = "deny"' 'yanked = "warn"'
  expect "yanked no longer denied" fail "$tmp/noyank.toml"
  says "yanked must be"
  mutate deny.toml "$tmp/nounsound.toml" 'unsound = "all"' 'unsound = "none"'
  expect "unsound no longer checked" fail "$tmp/nounsound.toml"
  says "unsound must be"
  mutate deny.toml "$tmp/private.toml" 'ignore = false' 'ignore = true'
  expect "omriss's own crates no longer checked" fail "$tmp/private.toml"
  says "own crates are checked too"
  python3 -I - deny.toml "$tmp/noreason.toml" <<'PY'
import re, sys
s = open(sys.argv[1]).read()
s = re.sub(r', reason = "[^\n]*" \},', ' },', s, count=1)
open(sys.argv[2], "w").write(s)
PY
  expect "an ignore without its reason" fail "$tmp/noreason.toml"
  says "has no reason"
  printf '[licenses]\nallow = ["MIT"]\n' > "$tmp/empty.toml"
  expect "an emptied list is not vacuously fine" fail "$tmp/empty.toml"
  says "missing or was emptied"
  [ "$fails" -eq 0 ] && { echo "all deny-policy self-tests passed"; exit 0; } || { echo "$fails self-test(s) FAILED"; exit 1; }
fi
check "${1:-deny.toml}" "${2:-about.toml}"
