#!/usr/bin/env bash
# RFC-088: a scratch build in which the Dioxus event encoder's bug is put back, so that the input
# event of a text area over about 624 KB is LOST again and only the guard stands between a typed
# character and the file. For proving the guard on a release candidate; never shipped.
#
#     bash scripts/gui/build-lost-events.sh [--read-fails] [--answers-collected] OUT_DIR
#
#   (default)      events are lost; the guard recovers. `regress-large-input.sh` must pass.
#   --read-fails   events are lost AND the guard's read-back throws. `OMRISS_EXPECT=refused
#                  regress-large-input.sh` must pass: Save is refused with the message.
#   --answers-collected
#                  events are lost AND every page script is collected the moment it has ended,
#                  with what it sent and omriss had not yet read (RFC-090 §9.4): messages
#                  reach omriss 300 ms late, and a script that has sent one and ended loses
#                  its channel at once, as WebKit's collector does when it wins that race.
#                  `regress-large-input.sh` must pass: a script waits until omriss has its
#                  answer. It patches a scratch copy of dioxus-desktop.
#
# It builds the *committed* tree (`git archive HEAD`) in a temporary directory, so the working
# tree is never touched (OUT_DIR gets a file named `omriss`: the harness insists on that name), and
# it builds into its own target directory (the first build compiles everything:
# minutes). Set OMRISS_SCRATCH_TARGET to keep that directory somewhere else.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
fails=0
collected=0
while :; do
  case "${1:-}" in
    --read-fails) fails=1; shift ;;
    --answers-collected) collected=1; shift ;;
    *) break ;;
  esac
done
out=${1:?usage: build-lost-events.sh [--read-fails] [--answers-collected] OUT_DIR}
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git -C "$repo" archive HEAD | tar -x -C "$tmp"
cd "$tmp"

js=vendor/dioxus-interpreter-js/src/js/native.js
sed -i 's/btoa(bytesToBinaryString(encoded_data))/btoa(String.fromCharCode.apply(null,Array.from(encoded_data)))/;
        s/btoa(bytesToBinaryString(contents_bytes))/btoa(String.fromCharCode.apply(null,contents_bytes))/' "$js"
# Both call sites must be back to the old line, or this build proves nothing.
[ "$(grep -o 'String.fromCharCode.apply(null' "$js" | wc -l)" -ge 3 ] || { echo "the interpreter was not reverted" >&2; exit 1; }
! grep -q 'btoa(bytesToBinaryString' "$js" || { echo "a call site still chunks" >&2; exit 1; }

if [ "$fails" = 1 ]; then
  python3 - <<'PY'
p = 'crates/components/src/input_ledger.rs'
s = open(p).read()
old = "try {\n  const areas"
assert s.count(old) == 1, "the read-back script moved: update this script"
open(p, 'w').write(s.replace(old, "try {\n  throw new Error('read-back made to fail (test build)');\n  const areas"))
PY
fi

# A patched dependency changes the lock file, so that build cannot be `--locked`; `--offline`
# keeps every other version as it is.
lock=--locked
if [ "$collected" = 1 ]; then
  lock=--offline
  desktop=$(cargo metadata --format-version 1 --locked | python3 -c '
import json, os, sys
found = [p for p in json.load(sys.stdin)["packages"] if p["name"] == "dioxus-desktop"]
assert len(found) == 1, "one dioxus-desktop expected"
print(os.path.dirname(found[0]["manifest_path"]))')
  cp -r "$desktop" vendor/dioxus-desktop
  python3 - <<'PY'
def edit(path, old, new):
    s = open(path, encoding="utf-8").read()
    assert s.count(old) == 1, f"{path} moved: update this script ({old!r})"
    open(path, "w", encoding="utf-8").write(s.replace(old, new))

query = "vendor/dioxus-desktop/src/query.rs"
# Which queries have sent something.
edit(query, "/// Tracks what query ids are currently active\n",
     "thread_local! {\n    static SENT: RefCell<std::collections::HashSet<usize>> = Default::default();\n}\n\n"
     "/// Tracks what query ids are currently active\n")
# A message reaches Rust 300 ms late.
edit(query, "let _ = entry.channel_sender.unbounded_send(data);",
     "SENT.with(|s| s.borrow_mut().insert(id));\n"
     "                    let late = entry.channel_sender.clone();\n"
     "                    std::thread::spawn(move || {\n"
     "                        std::thread::sleep(std::time::Duration::from_millis(300));\n"
     "                        let _ = late.unbounded_send(data);\n"
     "                    });")
# The script has ended: if it had sent something, it is collected now. (The empty message only
# wakes whoever waits, who then finds the channel gone, unread answer and all.)
edit(query, """                        let _ = sender.send(Ok(data.unwrap_or_default()));
                    }
""", """                        let _ = sender.send(Ok(data.unwrap_or_default()));
                    }
                    if SENT.with(|s| s.borrow_mut().remove(&id)) {
                        let _ = entry.channel_sender.unbounded_send(Value::Null);
                        slab.remove(id);
                    }
""")
edit("Cargo.toml", "[patch.crates-io]\n",
     '[patch.crates-io]\ndioxus-desktop = { path = "vendor/dioxus-desktop" }\n')
PY
  cargo tree --offline -p omriss -i dioxus-desktop | head -1 | grep -q 'vendor/dioxus-desktop' \
    || { echo "the patched dioxus-desktop is not the one that would be built" >&2; exit 1; }
fi

CARGO_TARGET_DIR=${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-lost-events} \
  cargo build --release $lock -p omriss
cp "${OMRISS_SCRATCH_TARGET:-$repo/target/scratch-lost-events}/release/omriss" "$out/omriss"
what='events lost'
[ "$fails" = 0 ] || what="$what, read-back fails"
[ "$collected" = 0 ] || what="$what, answers collected"
echo "built $out/omriss ($what)"
