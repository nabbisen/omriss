#!/usr/bin/env bash
# RFC-074 §23.2: which runners `flatpak.yml` runs on.
#
#   EVENT_NAME=push REF_TYPE=tag scripts/flatpak-matrix.sh    prints the matrix as JSON, for the workflow's output
#   scripts/flatpak-matrix.sh --self-test                     the plan, and the workflow's wiring of it, shown to fail on a mutation
#
# G1-G5 hold on x86_64 and on aarch64 (Flatpak 1.16.6 on both; RFC-074 §23.2), and Flathub builds both. A week-old proof does
# not stand for a release, so a TAG runs the packaging gates on both architectures (`ubuntu-latest`, `ubuntu-26.04-arm`); every
# other run, a change to packaging/** and the rest, on x86_64 alone. No arm job runs on every push. A manual run takes the
# runner it is asked for, from a list (the input is a `choice`, and it is checked here again: it is data, not a name to trust).
#
# The self-test is CI's lint job's: a tag with one leg missing fails it before the tag exists.
set -euo pipefail
cd "$(dirname "$0")/.."

x86=ubuntu-latest
arm=ubuntu-26.04-arm
allowed="$x86 $arm ubuntu-24.04 ubuntu-24.04-arm"

plan() { # EVENT_NAME REF_TYPE RUNNER_INPUT -> JSON
  local event=$1 ref_type=$2 input=$3 r
  if [ "$event" = workflow_dispatch ]; then
    input=${input:-$x86}
    for r in $allowed; do
      [ "$r" = "$input" ] && { printf '{"runner":["%s"]}\n' "$input"; return 0; }
    done
    echo "flatpak-matrix: '$input' is not one of: $allowed" >&2
    return 1
  fi
  if [ "$ref_type" = tag ]; then printf '{"runner":["%s","%s"]}\n' "$x86" "$arm"
  else printf '{"runner":["%s"]}\n' "$x86"; fi
}

if [ "${1:-}" = --self-test ]; then
  fail=0
  say() { echo "flatpak-matrix: $*"; }
  expect() { # NAME WANT EVENT REF_TYPE INPUT
    local got
    got=$(plan "$3" "$4" "$5" 2>/dev/null) || got=refused
    if [ "$got" = "$2" ]; then say "self-test ok: $1"; else say "self-test FAIL: $1: wanted $2, got $got"; fail=1; fi
  }
  both='{"runner":["ubuntu-latest","ubuntu-26.04-arm"]}'
  one='{"runner":["ubuntu-latest"]}'
  expect "a tag runs both architectures" "$both" push tag ""
  expect "a push to main runs x86_64 alone" "$one" push branch ""
  expect "a pull request runs x86_64 alone" "$one" pull_request branch ""
  expect "a manual run with no input runs x86_64" "$one" workflow_dispatch branch ""
  expect "a manual run on the arm runner runs it alone" '{"runner":["ubuntu-26.04-arm"]}' workflow_dispatch branch ubuntu-26.04-arm
  expect "a manual run on a tag's ref still takes its input" '{"runner":["ubuntu-24.04"]}' workflow_dispatch tag ubuntu-24.04
  expect "a manual run with a runner that is not on the list is refused" refused workflow_dispatch branch 'ubuntu-latest"],"x":["'
  expect "a manual run with an unknown runner is refused" refused workflow_dispatch branch macos-latest

  # The wiring: the job takes its legs from this plan, and nothing else; a tag has no leg that the plan does not give it.
  wf=.github/workflows/flatpak.yml
  python3 -I - "$wf" <<'PY' || { say "self-test FAIL: the workflow's wiring (above)"; fail=1; }
import re, sys
text = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
text = re.sub(r"^\s*#.*\n", "", text, flags=re.M)
problems = []
m = re.search(r"^  plan:\n(.*?)(?=^  [a-z-]+:\n|\Z)", text, re.M | re.S)
if not m: problems.append("there is no `plan` job")
else:
    plan = m.group(1)
    if "scripts/flatpak-matrix.sh" not in plan: problems.append("`plan` does not run scripts/flatpak-matrix.sh")
    for var, src in (("EVENT_NAME", "github.event_name"), ("REF_TYPE", "github.ref_type"), ("RUNNER_INPUT", "github.event.inputs.runner")):
        if not re.search(rf"^\s+{var}: \${{{{ {re.escape(src)} }}}}$", plan, re.M): problems.append(f"`plan` does not pass {var} from {src}")
    if not re.search(r"^    outputs:\n      matrix: \${{ steps\.[a-z]+\.outputs\.matrix }}$", plan, re.M): problems.append("`plan` has no `matrix` output")
j = re.search(r"^  flatpak:\n(.*?)(?=^  [a-z-]+:\n|\Z)", text, re.M | re.S)
if not j: problems.append("there is no `flatpak` job")
else:
    job = j.group(1)
    if not re.search(r"^    needs: plan$", job, re.M): problems.append("`flatpak` does not need `plan`")
    if not re.search(r"^        runner: \${{ fromJSON\(needs\.plan\.outputs\.matrix\)\.runner }}$", job, re.M): problems.append("`flatpak`'s matrix is not the plan's")
    if not re.search(r"^    runs-on: \${{ matrix\.runner }}$", job, re.M): problems.append("`flatpak` does not run on the matrix's runner")
    if not re.search(r"^      fail-fast: false$", job, re.M): problems.append("one leg failing would stop the other: no `fail-fast: false`")
    if "name: flatpak-sandbox-evidence-${{ matrix.runner }}" not in job: problems.append("the evidence artifact's name is the same on both legs")
if not re.search(r"^    tags: \['\*'\]$", text, re.M): problems.append("`push` has no tags: a tag does not run it")
print("\n".join("flatpak-matrix: " + p for p in problems))
sys.exit(1 if problems else 0)
PY
  [ "$fail" = 0 ] && say "self-test ok: the workflow takes its legs from the plan" || true
  [ "$fail" = 0 ] || exit 1
  exit 0
fi

plan "${EVENT_NAME:?EVENT_NAME}" "${REF_TYPE:-}" "${RUNNER_INPUT:-}"
