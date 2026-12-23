#!/usr/bin/env bash
# RFC-074 §19.3, §20: the MetaInfo as AppStream and Flathub read it, checked where our CI can see it.
#
#   scripts/check-metainfo.sh [FILE]      FILE is the MetaInfo (default: packaging/linux/io.github.nabbisen.omriss.metainfo.xml)
#   scripts/check-metainfo.sh --self-test the checks refuse what they exist to refuse
#
# 1. `appstreamcli validate --strict --no-net`: every warning is an error. `--no-net` because the URLs of a release's screenshots
#    exist only once its tag is pushed (Flathub's own run has the network).
# 2. At least three screenshots (RFC-074 §17), each `<image>` a raw.githubusercontent.com address of OUR repository
#    whose path is docs/assets/FILE, and FILE is in this tree: appstreamcli cannot tell a typo in a name without the network.
#    (That the address names the RELEASE, not a branch, is `release-facts.sh pin`, in the tag commit.)
#
# ROOT names another tree than the repository (for the self-test).
set -uo pipefail
cd "$(dirname "$0")/.."
root=${ROOT:-.}
fail=0
say() { echo "check-metainfo: $*"; }
bad() { echo "check-metainfo: FAIL $*" >&2; fail=1; }

check() { # FILE
  local file=$1 out url n=0 file_name
  command -v appstreamcli >/dev/null || { bad "appstreamcli is not installed (the package is called appstream)"; return 1; }
  if out=$(appstreamcli validate --strict --no-net "$file" 2>&1); then say "appstreamcli validate --strict: ${out##*$'\n'}"
  else bad "appstreamcli validate --strict --no-net: $out"; return 1; fi
  while IFS= read -r url; do
    url=${url%$'\r'}
    n=$((n + 1))
    if [[ "$url" =~ ^https://raw\.githubusercontent\.com/nabbisen/omriss/[A-Za-z0-9._-]+/docs/assets/([A-Za-z0-9._-]+)$ ]]; then
      file_name=${BASH_REMATCH[1]}
      [ -f "$root/docs/assets/$file_name" ] || bad "$url: docs/assets/$file_name is not in this tree"
    else
      bad "$url is not https://raw.githubusercontent.com/nabbisen/omriss/<ref>/docs/assets/<file>"
    fi
  done < <(sed -n 's|.*<image[^>]*>\([^<]*\)</image>.*|\1|p' "$file")
  [ "$n" -ge 3 ] || bad "$n screenshot(s): the listing has at least three (RFC-074 §17)"
  [ "$fail" = 0 ] && say "$n screenshots, each a file of docs/assets"
  return "$fail"
}

if [ "${1:-}" = --self-test ]; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  mkdir -p "$t/docs/assets"; for i in 1 2 3; do cp docs/assets/screenshot-01.png "$t/docs/assets/screenshot-0$i.png"; done
  m=packaging/linux/io.github.nabbisen.omriss.metainfo.xml
  expect() { # pass|fail NAME FILE
    local want=$1 name=$2 got=fail
    ROOT=$t bash "$0" "$3" >/dev/null 2>&1 && got=pass
    if [ "$got" = "$want" ]; then say "self-test ok: $name ($got)"; else bad "self-test: $name should $want and it did $got"; fi
  }
  cp "$m" "$t/ok.xml"; expect pass "the MetaInfo as it is" "$t/ok.xml"
  sed '/<summary>/d' "$m" > "$t/x.xml"; expect fail "no summary" "$t/x.xml"
  sed 's|<developer id="io.github.nabbisen">|<developer>|' "$m" > "$t/x.xml"; expect fail "a developer with no id" "$t/x.xml"
  sed 's|screenshot-03.png|screenshot-09.png|' "$m" > "$t/x.xml"; expect fail "an image that is not in docs/assets" "$t/x.xml"
  sed 's|raw.githubusercontent.com/nabbisen/omriss|raw.githubusercontent.com/someone/else|' "$m" > "$t/x.xml"; expect fail "an image of another repository" "$t/x.xml"
  sed 's|/docs/assets/screenshot-02.png|/docs/screenshot-02.png|' "$m" > "$t/x.xml"; expect fail "an image outside docs/assets" "$t/x.xml"
  python3 -I - "$m" "$t/x.xml" <<'PY'
import re, sys
s = open(sys.argv[1], encoding="utf-8").read()
s = re.sub(r"    <screenshot>\n      <image>[^<]*screenshot-03.png</image>.*?</screenshot>\n", "", s, flags=re.S)
open(sys.argv[2], "w", encoding="utf-8").write(s)
PY
  expect fail "two screenshots, not three" "$t/x.xml"
  sed 's|<project_license>Apache-2.0|<project_license>Not-A-Licence|' "$m" > "$t/x.xml"; expect fail "a licence that is not an SPDX id" "$t/x.xml"
  [ "$fail" = 0 ] && say "self-test ok" || exit 1
  exit 0
fi

check "${1:-packaging/linux/io.github.nabbisen.omriss.metainfo.xml}"
exit "$fail"
