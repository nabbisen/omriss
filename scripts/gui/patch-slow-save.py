"""Make every durable write of a source tree stop N ms after its fsync, as a slow disk does (RFC-093 section 3 point 5, 4.7).

    python patch-slow-save.py SOURCE_ROOT MILLISECONDS

A scratch-build patch: it edits the tree it is given (never the repository's own), and nothing of it is in the product. The
Linux harness does the same inside `build-late-typing.sh --slow-save`; the Windows job (`windows-save-gap.yml`) calls this
before it builds. Fails if the line to patch is not found exactly once, so a changed `write_durably` cannot make a build that is
quietly not slow.
"""
import pathlib
import sys

root, ms = pathlib.Path(sys.argv[1]), int(sys.argv[2])
path = root / "crates/app/src/file/durable_write.rs"
text = path.read_text(encoding="utf-8")
old = "    file.sync_all()?;\n    drop(file);"
new = f"    file.sync_all()?;\n    std::thread::sleep(std::time::Duration::from_millis({ms}));\n    drop(file);"
if text.count(old) != 1:
    sys.exit(f"patch-slow-save: expected one `{old.splitlines()[0].strip()}` in {path}, found {text.count(old)}")
path.write_text(text.replace(old, new), encoding="utf-8")
print(f"patched {path}: every save stops {ms} ms after its fsync")
