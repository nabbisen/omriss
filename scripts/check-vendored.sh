#!/usr/bin/env bash
# RFC-088 §3.1: omriss carries one patched copy of dioxus-interpreter-js under
# vendor/. This script keeps that copy to exactly the recorded change and keeps
# it from outliving the Dioxus version it was made for.
#
#  1. The vendored crate, compared with the registry's crate of the same version
#     (checked against the checksum recorded below), differs by exactly the diff
#     recorded in vendor/dioxus-interpreter-js.diff. One more byte, or one more
#     file, fails.
#  2. Cargo.lock uses the vendored crate (a path package, not the registry's), and
#     dioxus and dioxus-desktop are at the same version as it. After a Dioxus
#     bump the patch is either dropped (upstream fixed it) or remade; leaving it
#     behind fails here.
#
#   scripts/check-vendored.sh              check the tree
#   scripts/check-vendored.sh --self-test  the check against copies with a break
#                                          that must be caught
#   scripts/check-vendored.sh --update     rewrite the recorded diff (a reviewed
#                                          act: the recorded diff is the change)
#
# Needs bash, git, tar, sha256sum, and curl when the crate is not in the cargo
# cache. CI's lint job has all of them.
set -euo pipefail
cd "$(dirname "$0")/.."

NAME=dioxus-interpreter-js
VERSION=0.7.9
# The checksum cargo recorded in Cargo.lock for the registry's crate, from before
# the patch replaced it. It is what we compare against, so it is what we trust.
SHA256=11999d6eb5bb179a9512dad30e5de408aab66f2cb65de9098c9fbe02927e2978
VENDORED=vendor/$NAME
# Files the vendored directory has that the registry's crate does not: the
# licence texts the crate did not ship, and the note on the patch. Anything else
# added is a change that is not recorded.
ADDED="LICENSE-APACHE LICENSE-MIT OMRISS-PATCH.md"
RECORDED=vendor/$NAME.diff

die() { echo "check-vendored: $*" >&2; exit 1; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# Puts the registry's crate, unpacked, at $tmp/upstream/$NAME-$VERSION.
fetch_upstream() {
  [ -d "$tmp/upstream/$NAME-$VERSION" ] && return 0
  local crate="" f
  for f in "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/"$NAME-$VERSION.crate"; do
    [ -f "$f" ] && { crate=$f; break; }
  done
  if [ -z "$crate" ]; then
    crate=$tmp/$NAME-$VERSION.crate
    curl --fail --silent --show-error --location --proto '=https' --tlsv1.2 \
      --output "$crate" "https://static.crates.io/crates/$NAME/$NAME-$VERSION.crate" \
      || die "cannot fetch $NAME $VERSION from the registry"
  fi
  echo "$SHA256  $crate" | sha256sum --check --status \
    || die "$crate does not match the recorded checksum"
  mkdir -p "$tmp/upstream"
  tar -xzf "$crate" -C "$tmp/upstream"
  [ -d "$tmp/upstream/$NAME-$VERSION" ] || die "unexpected layout in $crate"
}

# The change as a diff: registry crate (a/) against the given vendored dir (b/).
# Paths are relative and the output has no timestamps, so it is the same
# everywhere.
actual_diff() { # $1 = vendored dir
  local w
  w=$(mktemp -d "$tmp/w.XXXXXX")
  cp -r "$tmp/upstream/$NAME-$VERSION" "$w/a"
  cp -r "$1" "$w/b"
  rm -f "$w/b/.cargo-ok"
  # The added files are checked as a list, not as text (they are not code).
  local f
  for f in $ADDED; do rm -f "$w/b/$f"; done
  (cd "$w" && git -c core.autocrlf=false -c core.quotepath=off -c diff.renames=false \
    diff --no-index --no-color --no-ext-diff a b) || true
}

# Prints the problems with a vendored dir and a lockfile, one per line.
problems() { # $1 = vendored dir, $2 = recorded diff, $3 = Cargo.lock
  local vendored=$1 recorded=$2 lock=$3
  fetch_upstream
  local f missing=""
  for f in $ADDED; do [ -f "$vendored/$f" ] || missing="$missing $f"; done
  [ -z "$missing" ] || echo "the vendored crate lacks:$missing"
  local got
  got=$(actual_diff "$vendored")
  if ! diff -u "$recorded" <(printf '%s\n' "$got") >"$tmp/diffdiff" 2>&1; then
    echo "the vendored crate is not the registry's $NAME $VERSION plus the recorded change:"
    sed 's/^/    /' "$tmp/diffdiff" | head -40
  fi
  local vver
  vver=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$vendored/Cargo.toml" | head -1)
  [ "$vver" = "$VERSION" ] || echo "vendored Cargo.toml says version $vver, this script is for $VERSION"
  # name -> "version<TAB>source or -"
  awk -v want="$NAME dioxus dioxus-desktop" '
    BEGIN { n = split(want, w, " "); for (i = 1; i <= n; i++) wanted[w[i]] = 1 }
    /^\[\[package\]\]/ { if (name in wanted) print name "\t" ver "\t" (src == "" ? "-" : src); name = ""; ver = ""; src = "" }
    /^name = /    { gsub(/"/, "", $3); name = $3 }
    /^version = / { gsub(/"/, "", $3); ver = $3 }
    /^source = /  { src = $3 }
    END { if (name in wanted) print name "\t" ver "\t" (src == "" ? "-" : src) }
  ' "$lock" >"$tmp/lockpkgs"
  local pkg ver src
  for pkg in $NAME dioxus dioxus-desktop; do
    if ! IFS=$'\t' read -r _ ver src < <(grep -P "^$pkg\t" "$tmp/lockpkgs"); then
      echo "Cargo.lock has no $pkg"; continue
    fi
    [ "$ver" = "$VERSION" ] || echo "Cargo.lock has $pkg $ver; the vendored crate is for $VERSION: drop the patch (if Dioxus fixed it) or remake it for $ver"
    if [ "$pkg" = "$NAME" ] && [ "$src" != "-" ]; then
      echo "Cargo.lock takes $NAME from the registry ($src): the [patch.crates-io] section is not in use"
    fi
  done
}

run_check() {
  local out
  out=$(problems "$VENDORED" "$RECORDED" Cargo.lock)
  if [ -n "$out" ]; then
    echo "$out" >&2
    return 1
  fi
}

case "${1:-}" in
  --update)
    fetch_upstream
    actual_diff "$VENDORED" >"$RECORDED"
    echo "wrote $RECORDED ($(grep -c '^diff --git' "$RECORDED") files)"
    ;;
  --self-test)
    fails=0
    expect() { # $1 = label, $2 = "fail"|"pass", rest = problems args
      local label=$1 want=$2 out
      shift 2
      out=$(problems "$@")
      if [ "$want" = fail ] && [ -n "$out" ]; then echo "ok    $label"
      elif [ "$want" = pass ] && [ -z "$out" ]; then echo "ok    $label"
      else echo "FAIL  $label (wanted $want)"; [ -n "$out" ] && echo "$out" | head -5; fails=$((fails + 1)); fi
    }
    copy() { rm -rf "$tmp/t"; mkdir -p "$tmp/t"; cp -r "$VENDORED" "$tmp/t/v"; }
    expect "the tree as it is" pass "$VENDORED" "$RECORDED" Cargo.lock
    copy; printf ' ' >>"$tmp/t/v/src/js/native.js"
    expect "one more byte in the patched js" fail "$tmp/t/v" "$RECORDED" Cargo.lock
    copy; sed -i 's/i+=8192/i+=8191/' "$tmp/t/v/src/js/native.js"
    expect "the change itself altered" fail "$tmp/t/v" "$RECORDED" Cargo.lock
    copy; printf '\n' >>"$tmp/t/v/src/js/core.js"
    expect "a byte in a file the change does not touch" fail "$tmp/t/v" "$RECORDED" Cargo.lock
    copy; : >"$tmp/t/v/src/extra.rs"
    expect "one more file" fail "$tmp/t/v" "$RECORDED" Cargo.lock
    copy; rm "$tmp/t/v/src/lib.rs"
    expect "one file less" fail "$tmp/t/v" "$RECORDED" Cargo.lock
    sed 's/^version = "0.7.9"$/version = "0.7.10"/' Cargo.lock >"$tmp/lock-bumped"
    expect "Dioxus bumped past the vendored version" fail "$VENDORED" "$RECORDED" "$tmp/lock-bumped"
    awk '/^name = "dioxus-interpreter-js"$/ { print; getline; print; print "source = \"registry+https://github.com/rust-lang/crates.io-index\""; next } { print }' \
      Cargo.lock >"$tmp/lock-unpatched"
    expect "the lockfile takes the registry's crate" fail "$VENDORED" "$RECORDED" "$tmp/lock-unpatched"
    [ "$fails" -eq 0 ] && { echo "all vendored-crate self-tests passed"; exit 0; } || { echo "$fails self-test(s) FAILED"; exit 1; }
    ;;
  "")
    run_check || exit 1
    echo "vendored $NAME is the registry's $VERSION plus the recorded change; Cargo.lock uses it"
    ;;
  *) die "usage: check-vendored.sh [--self-test|--update]" ;;
esac
