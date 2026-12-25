#!/usr/bin/env bash
# Does anything in the Rust standard library lack a notice? (RFC-089 §9.5)
#
#   scripts/check-std-notices.sh               check the installed toolchain (CI; needs rust-src)
#   scripts/check-std-notices.sh --self-test   the check against things that must trip it
#
# The standard library is linked into omriss and is not in omriss's Cargo.lock. Its notices come
# from two places: Rust's own list, COPYRIGHT-library.html, which the packages carry, and
# THIRD-PARTY-LICENSES.md. A new toolchain can add to the library something neither names. This
# compares the library's source (the rust-src component) with both, and fails naming what is in
# neither:
#
#   - every package of library/Cargo.lock that comes from a registry. Covered if Rust's list names
#     that name and version; or if THIRD-PARTY-LICENSES.md shows, for that name at any version, a
#     text that is one of the licence files the library's own copy of it ships.
#   - the packages of that lock file with no source are Rust's repository itself, under the licences
#     the standard library's section gives. Except where a directory brings a licence file of its
#     own (libm inside compiler_builtins is no package of the lock file at all): every licence file
#     under library/, outside vendor/, must name only the Rust Project, or be a LICENSE-APACHE with
#     no copyright line, or be in a directory Rust's list names, or be quoted in the standard
#     library's section.
#
# One list for every target: the lock file has what any target links, so a target that links less
# (MSVC has no addr2line, object or miniz_oxide) is given more notices than it needs, never fewer.
#
# STD_LIBRARY names the library's source, STD_NOTICES_FILE Rust's list and NOTICES_FILE ours.
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "check-std-notices: $*" >&2; exit 1; }

library=${STD_LIBRARY:-}
html=${STD_NOTICES_FILE:-}
ours=${NOTICES_FILE:-THIRD-PARTY-LICENSES.md}
if [ -z "$library" ] || [ -z "$html" ]; then
  sysroot=$(rustc --print sysroot) || die "rustc did not say where its sysroot is"
  library=${library:-$sysroot/lib/rustlib/src/rust/library}
  html=${html:-$sysroot/share/doc/rust/COPYRIGHT-library.html}
fi

check() {
  [ -f "$library/Cargo.lock" ] \
    || die "no $library/Cargo.lock: the rust-src component is needed (rustup component add rust-src)"
  [ -f "$html" ] || die "no $html: the toolchain has no list of the standard library's notices"
  [ -f "$ours" ] || die "no $ours"
  python3 -I - "$library" "$html" "$ours" <<'PY'
import os, re, sys

library, html_file, ours_file = sys.argv[1:4]
problems, notes = [], []

def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()

# A licence text, for comparing: line endings, trailing blanks and surrounding blank lines aside.
def plain(text):
    return "\n".join(line.rstrip() for line in text.replace("\r\n", "\n").split("\n")).strip("\n")

LICENCE = re.compile(r"(licen[sc]e|copying|copyright|unlicense|notice)([-._].*)?$", re.I)

def licence_files(root, skip=()):
    for base, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if os.path.relpath(os.path.join(base, d), root) not in skip)
        for name in sorted(names):
            if LICENCE.match(name) and not name.endswith(".rs"):
                yield os.path.join(base, name)

# Rust's list: the crates it names, and the directories of Rust's repository it names.
html = read(html_file)
in_html = set(re.findall(r"<h3>📦 ([^<\s]+)</h3>", html))
html_dirs = {d.strip("/") for d in re.findall(r"<b>File/Directory:</b>\s*<code>([^<]+)</code>", html)} - {"."}
if not in_html:
    print(f"{html_file} names no crate: its form has changed, and this check can no longer read it")
    sys.exit(1)

# Ours: each text block with the "- name version" lines above it; and the blocks of the standard
# library's section.
blocks_of, std_blocks, pending, text, heading = {}, set(), [], None, ""
for line in read(ours_file).split("\n"):
    if text is not None:
        if line == "~~~~":
            body = plain("\n".join(text))
            for name in pending:
                blocks_of.setdefault(name, []).append(body)
            if heading == "## The Rust standard library":
                std_blocks.add(body)
            pending, text = [], None
        else:
            text.append(line)
    elif line == "~~~~text":
        text = []
    elif line.startswith("## "):
        heading, pending = line, []
    else:
        m = re.match(r"- (\S+) \d", line)
        if m:
            pending.append(m.group(1))

# The registry packages of the library's lock file.
registry = 0
for block in read(os.path.join(library, "Cargo.lock")).split("[[package]]")[1:]:
    name = re.search(r'^name = "([^"]+)"', block, re.M).group(1)
    version = re.search(r'^version = "([^"]+)"', block, re.M).group(1)
    if not re.search(r"^source = ", block, re.M):
        continue
    registry += 1
    if f"{name}-{version}" in in_html:
        continue
    folder = os.path.join(library, "vendor", f"{name}-{version}")
    shipped = {plain(read(f)): os.path.relpath(f, folder) for f in licence_files(folder)}
    if name not in blocks_of:
        problems.append(f"{name} {version} is part of the standard library, and neither Rust's list nor "
                        f"{os.path.basename(ours_file)} names it")
    elif not shipped:
        problems.append(f"{name} {version}: Rust's list does not name it, and {folder} has no licence file "
                        "to compare with ours")
    elif not any(b in shipped for b in blocks_of[name]):
        problems.append(f"{name} {version}: Rust's list does not name it, and the text we show for {name} is "
                        "none of the licence files the standard library's copy ships")
    else:
        notes.append(f"{name} {version}")
if not registry:
    problems.append("the library's Cargo.lock has no registry package: its form has changed")

# Licence files inside Rust's own repository.
RUST = re.compile(r"the rust project (developers|contributors)", re.I)
# A line that starts "Copyright" and has a year or a sign. Not "(c)" alone: Apache's clause 4(c).
HOLDER = re.compile(r"^\s*copyright\b.*(\(c\)|©|\d{4})", re.I)
own = 0
for path in licence_files(library, skip=("vendor",)):
    rel = os.path.relpath(path, library).replace(os.sep, "/")
    body = read(path)
    holders = [line for line in body.split("\n") if HOLDER.match(line)]
    if holders and all(RUST.search(line) for line in holders):
        continue
    if not holders and os.path.basename(path) == "LICENSE-APACHE":
        continue
    if any(f"library/{rel}".startswith(d + "/") for d in html_dirs):
        continue
    if plain(body) in std_blocks:
        own += 1
        continue
    problems.append(f"library/{rel} names a holder other than the Rust Project; Rust's list does not name its "
                    "directory and the standard library's section does not quote it")

if problems:
    print("\n".join(problems))
    sys.exit(1)
print(f"{registry} registry packages of the standard library are covered; from our texts: {', '.join(notes)}; "
      f"{own} licence files of Rust's repository are quoted in our section")
PY
}

self_test() {
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/std-notices-test.XXXXXX"); trap 'rm -rf "$tmp"' EXIT
  local fails=0
  # A copy of the parts of the library's source that the check reads.
  skeleton() { # $1 = where
    mkdir -p "$1"
    (cd "$library" && find . -type f \( -name Cargo.lock -path ./Cargo.lock -o -iname 'licen[sc]e*' \
        -o -iname 'copying*' -o -iname 'copyright*' -o -iname 'unlicense*' -o -iname 'notice*' \) -print0 \
      | xargs -0 cp --parents -t "$1")
  }
  edit() { python3 -I - "$1" "$2" "$3" <<'PY'
import sys
path, old, new = sys.argv[1:4]
s = open(path, encoding="utf-8").read()
assert old in s, old
open(path, "w", encoding="utf-8").write(s.replace(old, new))
PY
  }
  expect() { # label, a pattern the output must say, then env assignments
    local label=$1 pattern=$2; shift 2
    if env "$@" bash scripts/check-std-notices.sh > "$tmp/out" 2>&1; then
      echo "FAIL  $label (the check passed)"; fails=$((fails + 1))
    elif grep -q -- "$pattern" "$tmp/out"; then
      echo "ok    $label"
    else
      echo "FAIL  $label (it failed, but not saying '$pattern')"; tail -15 "$tmp/out"; fails=$((fails + 1))
    fi
  }
  passes() { # label, then env assignments
    local label=$1; shift
    if env "$@" bash scripts/check-std-notices.sh > "$tmp/out" 2>&1; then
      echo "ok    $label"
    else
      echo "FAIL  $label"; tail -15 "$tmp/out"; fails=$((fails + 1))
    fi
  }
  passes "the installed toolchain and the committed file"

  # Take the "- name version" line and its text block out of a copy of ours.
  without() { # $1 = name, $2 = the copy
    python3 -I - "$ours" "$2" "$1" <<'PY'
import re, sys
s = open(sys.argv[1], encoding="utf-8").read()
s, n = re.subn(r"^- " + re.escape(sys.argv[3]) + r" \d[^\n]*\n\n~~~~text\n.*?\n~~~~\n", "", s, flags=re.M | re.S)
assert n == 1, n
open(sys.argv[2], "w", encoding="utf-8").write(s)
PY
  }

  # THE SUBJECTS. A case needs a crate in a certain role ("Rust's list does not name it, and our text covers
  # it"), and which crate has which role is a fact about the toolchain: 1.101.0 moved adler2, memchr and
  # miniz_oxide into Rust's list (RFC-089 §11). So no case names a crate. This lists, from the library's lock
  # file, Rust's list and our file, every crate that can play each role, and a role with no crate fails the
  # self-test (and says which): a case with nothing to test must not pass.
  #   covered  the library has it, Rust's list does not name it, we show its name with one of the licence
  #            files its own copy ships, and its entry in our file stands alone (so it can be taken out)
  #   listed   Rust's list names it at that version, and we do not show its name
  #   own      a licence file in Rust's own repository that names a holder other than the Rust Project, whose
  #            directory Rust's list does not name, quoted by exactly one entry of our standard library section
  subjects() { # library, Rust's list, ours
    python3 -I - "$1" "$2" "$3" <<'PY'
import os, re, sys

library, html_file, ours_file = sys.argv[1:4]

def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read()

def plain(text):
    return "\n".join(line.rstrip() for line in text.replace("\r\n", "\n").split("\n")).strip("\n")

LICENCE = re.compile(r"(licen[sc]e|copying|copyright|unlicense|notice)([-._].*)?$", re.I)

def licence_files(root, skip=()):
    for base, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if os.path.relpath(os.path.join(base, d), root) not in skip)
        for name in sorted(names):
            if LICENCE.match(name) and not name.endswith(".rs"):
                yield os.path.join(base, name)

html = read(html_file)
in_html = set(re.findall(r"<h3>📦 ([^<\s]+)</h3>", html))
html_dirs = {d.strip("/") for d in re.findall(r"<b>File/Directory:</b>\s*<code>([^<]+)</code>", html)} - {"."}

ours_text = read(ours_file)
blocks_of, entries, pending, text, heading = {}, [], [], None, ""
for line in ours_text.split("\n"):
    if text is not None:
        if line == "~~~~":
            body = plain("\n".join(text))
            for name in pending:
                blocks_of.setdefault(name, []).append(body)
            entries.append((heading, list(pending), body))
            pending, text = [], None
        else:
            text.append(line)
    elif line == "~~~~text":
        text = []
    elif line.startswith("## "):
        heading, pending = line, []
    else:
        m = re.match(r"- (\S+) \d", line)
        if m:
            pending.append(m.group(1))

def standalone(name):  # the entry that `without` takes out, and nothing else
    return len(re.findall(r"^- " + re.escape(name) + r" \d[^\n]*\n\n~~~~text\n.*?\n~~~~\n", ours_text, re.M | re.S)) == 1

covered, listed, own = [], [], []
for block in read(os.path.join(library, "Cargo.lock")).split("[[package]]")[1:]:
    name = re.search(r'^name = "([^"]+)"', block, re.M).group(1)
    version = re.search(r'^version = "([^"]+)"', block, re.M).group(1)
    if not re.search(r"^source = ", block, re.M):
        continue
    nv = f"{name}-{version}"
    if nv in in_html:
        if name not in blocks_of:
            listed.append((name, version))
        continue
    if name not in blocks_of or not standalone(name):
        continue
    shipped = {plain(read(f)) for f in licence_files(os.path.join(library, "vendor", nv))}
    if any(b in shipped for b in blocks_of[name]):
        covered.append((name, version))

RUST = re.compile(r"the rust project (developers|contributors)", re.I)
HOLDER = re.compile(r"^\s*copyright\b.*(\(c\)|©|\d{4})", re.I)
std = [e for e in entries if e[0] == "## The Rust standard library"]
for path in licence_files(library, skip=("vendor",)):
    rel = os.path.relpath(path, library).replace(os.sep, "/")
    body = read(path)
    holders = [line for line in body.split("\n") if HOLDER.match(line)]
    if (holders and all(RUST.search(line) for line in holders)) or (not holders and os.path.basename(path) == "LICENSE-APACHE"):
        continue
    if any(f"library/{rel}".startswith(d + "/") for d in html_dirs):
        continue
    quoting = [e for e in std if e[2] == plain(body)]
    if len(quoting) == 1 and len(quoting[0][1]) == 1 and standalone(quoting[0][1][0]):
        own.append((rel, quoting[0][1][0]))

missing = []
for kind, found, what in (
        ("covered", covered, "crate that Rust's list does not name and our text covers"),
        ("listed", listed, "crate that Rust's list names and our file does not show"),
        ("own", own, "licence file of Rust's repository that only our section quotes")):
    for item in found:
        print(kind, *item, sep="\t")
    if not found:
        missing.append(what)
if missing:
    sys.stderr.write("self-test premise: this toolchain's standard library has no " + "; no ".join(missing) +
                     ". A case with nothing to test must not pass\n")
    sys.exit(1)
PY
  }
  subject() { awk -F'\t' -v k="$1" -v n="$2" '$1 == k { print $n; exit }' "$tmp/subjects"; }  # kind, column

  if ! subjects "$library" "$html" "$ours" > "$tmp/subjects" 2> "$tmp/subjects.err"; then
    echo "FAIL  the cases' subjects: a role no crate of this toolchain plays"; cat "$tmp/subjects.err"
    fails=$((fails + 1))
  else
    echo "ok    the cases' subjects, from this toolchain: $(subject covered 2) $(subject covered 3), $(subject listed 2) $(subject listed 3), $(subject own 2)"
    local cov cov_v lis lis_v own_rel own_name
    cov=$(subject covered 2); cov_v=$(subject covered 3)
    lis=$(subject listed 2); lis_v=$(subject listed 3)
    own_rel=$(subject own 2); own_name=$(subject own 3)

    without "$cov" "$tmp/no-cov.md"
    expect "$cov taken out of our section" "^$cov .* neither Rust's list nor" NOTICES_FILE="$tmp/no-cov.md"
    without "$own_name" "$tmp/no-own.md"
    expect "$own_name taken out of our section" "^library/$own_rel names a holder" NOTICES_FILE="$tmp/no-own.md"

    skeleton "$tmp/fake"
    ! grep -q 'omriss-fake-crate' "$library/Cargo.lock" || { echo "FAIL  the made-up crate is in the library's lock file"; fails=$((fails + 1)); }
    printf '\n[[package]]\nname = "omriss-fake-crate"\nversion = "1.0.0"\nsource = "registry+x"\n' >> "$tmp/fake/Cargo.lock"
    expect "a crate nobody names in the lock file" "^omriss-fake-crate 1.0.0 .* neither" STD_LIBRARY="$tmp/fake"

    licences_of() { # the licence files of the library's copy of $1, to $2, as the check reads them
      mkdir -p "$2"
      (cd "$library/vendor/$1" && find . -type f ! -name '*.rs' \( -iname 'licen[sc]e*' -o -iname 'copying*' \
          -o -iname 'copyright*' -o -iname 'unlicense*' -o -iname 'notice*' \) -print0 | xargs -0 cp --parents -t "$2")
    }
    skeleton "$tmp/text"
    licences_of "$cov-$cov_v" "$tmp/text/vendor/$cov-$cov_v"
    find "$tmp/text/vendor/$cov-$cov_v" -type f -exec sh -c 'printf "one more condition\n" >> "$1"' _ {} \;
    expect "$cov's licence text differs" "^$cov .* is none of the licence files" STD_LIBRARY="$tmp/text"

    # The same crate at a version nobody names, with the text we show: covered.
    skeleton "$tmp/moved"
    licences_of "$cov-$cov_v" "$tmp/moved/vendor/$cov-99.0.0"
    edit "$tmp/moved/Cargo.lock" "name = \"$cov\"
version = \"$cov_v\"" "name = \"$cov\"
version = \"99.0.0\""
    passes "another version of $cov, which we show, with the same text" STD_LIBRARY="$tmp/moved"

    # Rust's list names a name and a version. Another version is not covered by it.
    skeleton "$tmp/listed"
    edit "$tmp/listed/Cargo.lock" "name = \"$lis\"
version = \"$lis_v\"" "name = \"$lis\"
version = \"99.0.0\""
    expect "another version of $lis, which only Rust's list names" "^$lis 99.0.0 .* neither" STD_LIBRARY="$tmp/listed"

    # The path is made up: its premise is that nothing names it, nor the directory it is in.
    skeleton "$tmp/newfile"
    [ ! -e "$library/core/borrowed" ] || { echo "FAIL  library/core/borrowed exists"; fails=$((fails + 1)); }
    mkdir -p "$tmp/newfile/core/borrowed"
    printf 'Copyright (c) 2024 Somebody Else\n' > "$tmp/newfile/core/borrowed/LICENSE"
    expect "a new third-party licence file in Rust's repository" "^library/core/borrowed/LICENSE names a holder" \
      STD_LIBRARY="$tmp/newfile"

    # The subjects themselves: where a role has no crate, they say so, and the self-test is red.
    python3 -I - "$library" "$tmp/all.html" <<'PY'
import re, sys
lock = open(sys.argv[1] + "/Cargo.lock", encoding="utf-8").read()
names = []
for block in lock.split("[[package]]")[1:]:
    if re.search(r"^source = ", block, re.M):
        names.append(re.search(r'^name = "([^"]+)"', block, re.M).group(1) + "-" + re.search(r'^version = "([^"]+)"', block, re.M).group(1))
open(sys.argv[2], "w", encoding="utf-8").write("".join(f"<h3>📦 {n}</h3>\n" for n in names))
PY
    local role
    role() { # label, a pattern the message must say, then the library, Rust's list and ours
      local label=$1 pattern=$2; shift 2
      if subjects "$@" > /dev/null 2> "$tmp/role.err"; then
        echo "FAIL  $label (a subject was found)"; fails=$((fails + 1))
      elif grep -q -- "$pattern" "$tmp/role.err"; then
        echo "ok    $label"
      else
        echo "FAIL  $label (it failed, but not saying '$pattern')"; cat "$tmp/role.err"; fails=$((fails + 1))
      fi
    }
    role "Rust's list names every crate: no crate is left for our text to cover" "no crate that Rust's list does not name" \
      "$library" "$tmp/all.html" "$ours"
    printf '<h3>📦 omriss-fake-crate-1.0.0</h3>\n' > "$tmp/one.html"
    role "Rust's list names no crate of the library: none is left for it alone" "no crate that Rust's list names" \
      "$library" "$tmp/one.html" "$ours"
    skeleton "$tmp/noown"
    while IFS= read -r f; do   # every file that only our section quotes, not just the first
      [ -f "$tmp/noown/$f" ] || { echo "FAIL  the skeleton has no $f"; fails=$((fails + 1)); }
      rm -f "$tmp/noown/$f"
    done < <(awk -F'\t' '$1 == "own" { print $2 }' "$tmp/subjects")
    role "no licence file of Rust's repository is left for our section to quote" "no licence file of Rust's repository" \
      "$tmp/noown" "$html" "$ours"
  fi

  expect "no rust-src component" "the rust-src component is needed" STD_LIBRARY="$tmp/none"
  printf '<html></html>\n' > "$tmp/empty.html"
  expect "Rust's list in a form this cannot read" "names no crate" STD_NOTICES_FILE="$tmp/empty.html"

  [ "$fails" -eq 0 ] && { echo "all check-std-notices self-tests passed"; exit 0; }
  echo "$fails self-test(s) FAILED"; exit 1
}

case "${1:-}" in
  "") check ;;
  --self-test) self_test ;;
  *) die "usage: check-std-notices.sh [--self-test]" ;;
esac
