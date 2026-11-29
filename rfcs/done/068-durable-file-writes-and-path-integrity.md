# RFC-068: Durable File Writes and Path Integrity

**Project:** omriss — Omriss Editor
**Milestone:** M13 — durability hardening (0.18.0)
**Status.** Implemented (0.18.0) — PR 1–4 (`a69e43c`, `e4165ad`, `571b047`, `bf9c661`, `118a111`, `3ab2508`): one durable write; lossless paths; external changes by content with an undoable Reload; a choice that loses text is never primary; a 100 MB byte ceiling before reading, a 1,000,000-node structure ceiling while parsing, and a 1 MB editing limit for plain file text by §14's rule. The loss Task 030 found is RFC-088's.
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, QA engineer
**Depends on:** RFC-015, RFC-016, RFC-018
**Related RFCs:** RFC-035, RFC-036, RFC-039

---

## 1. Summary

The save path is documented as satisfying NFR-REL-003 "atomic". The rename is
atomic; nothing around it is. Saving can lose data on power loss, silently break
a symlinked file, widen file permissions, and — on a non-UTF-8 path — crash the
app at startup before a file is ever opened.

For a product whose single differentiating promise is that it does not damage
your file, the write path deserves the same rigour as the edit path. It does not
currently have it.

**Source of this RFC:** AUDIT-0170-006, -022, -023, -024, and -038.

## 2. The defects

### 2.1 Not crash-safe

`crates/app/src/file/file_dialog.rs:84-103`. No `sync_all` on the temp file and
no directory fsync, so after a power loss the rename can be visible while the
data is not. The file is then empty or truncated — the outcome the atomic-rename
pattern exists to prevent.

### 2.2 Breaks symlinks

`fs::rename` onto a symlinked path **replaces the link with a regular file**. A
vault, a dotfile repository, or a synced folder silently stops receiving edits,
and the user has no way to notice from inside omriss.

### 2.3 Drops permissions

The temp file is created with the default mode, so a file the user set to `0600`
becomes world-readable after save — and is briefly world-readable at a
predictable path *during* it.

### 2.4 Leaks and collides

A failed rename leaves `.tmp.omriss` behind. `with_extension` produces the same
temp name for `notes.md` and `notes.txt` in one directory, so two saves can
collide.

### 2.5 Panics on non-UTF-8 argv

`std::env::args()` panics on non-UTF-8 argv, so launching from a file manager on
a file whose name is not valid UTF-8 crashes at startup. Paths are then carried
as `String` via `path.display()`, which is lossy — a path that survived open
would be **saved to a different path**.

### 2.6 External-modification detection is weak

Detection is `disk_mtime > saved_mtime` only. Equal-second timestamps, and any
tool restoring an older mtime (`git checkout`, `rsync --times`, `touch -d`),
defeat it; omriss then overwrites without asking. The dialog it does show offers
Overwrite / Save As / Cancel — **no Reload**, which RFC-016 §4 requires.

### 2.7 Settings are written non-atomically

`storage/settings.rs:76-87` uses a plain `fs::write`. A crash mid-write leaves
truncated TOML, which `load()` silently discards, resetting every preference
including recent files with no notice. The document path is more careful than
this one; both should use the same primitive.

### 2.8 No size bound on open

`fs::read` loads the whole file, then `text_bytes.to_vec()` copies it again, so
peak memory is ~2× the file — on the GUI thread, with no progress or cancel.
RFC-052 already defines a `TooLarge` error kind that nothing produces.

## 3. Design

One hardened primitive, used everywhere a file is written:

```rust
fn write_atomic(target: &Path, bytes: &[u8]) -> io::Result<()>
```

- `canonicalize` the target first, so a symlink is followed and the link
  survives;
- unique temp name in the target's directory;
- copy the target's permissions onto the temp file on Unix;
- `write_all` → `sync_all` → `rename` → fsync the directory;
- remove the temp file on any failure path.

Then: `args_os()` at startup, and `PathBuf`/`OsString` carried through
`StartupArg`, `OpenOutcome` and `file_name`, with the lossy string kept for
presentation only. `(len, mtime)` for modification detection with a content
re-read on a tie, and a Reload choice in the dialog. A documented size ceiling
producing RFC-052's `TooLarge`.

## 4. Non-goals

1. **No journalling or crash recovery of unsaved buffers.** This RFC makes a
   completed save durable; it does not add autosave.
2. **No change to the source-preservation path.** Bytes handed to
   `write_atomic` are already correct; this is about getting them onto disk.
3. **No Windows ACL work.** Permission preservation is Unix-only; Windows keeps
   default inheritance and this is stated rather than silently skipped.

## 5. Validation and test plan

- `write_atomic` preserves mode `0600` on Unix.
- Saving through a symlink leaves the symlink intact and updates the target.
- A simulated rename failure leaves no temp file behind.
- Two files with the same stem and different extensions save concurrently
  without collision.
- Non-UTF-8 path: open, edit, save, and confirm the bytes landed at the original
  path. Requires a fixture path constructed with `OsString` from raw bytes; on
  platforms where that is not constructible the test is skipped explicitly, not
  silently.
- Settings survive a truncated-write simulation.

## 6. Acceptance criteria

1. All writes route through `write_atomic`, documents and settings alike.
2. Symlinks, permissions and durability covered by tests.
3. No panic reachable from argv; paths round-trip losslessly.
4. Reload offered on external modification, per RFC-016 §4.
5. `TooLarge` produced by a documented ceiling.
6. NFR-REL-003's "atomic" claim is true of the implementation, or the claim is
   narrowed to what is actually guaranteed.

## 7. Against today's code, and the decisions (2026-11-28)

**Every defect in §2 is still present.** `write_atomic`
(`file_dialog.rs:113`) is `fs::write` of a temp file named by
`with_extension`, followed by `fs::rename`. `settings.rs:85` is a plain
`fs::write`. `main.rs:25` reads `std::env::args()`. Those three are the only
places the application writes a file or reads argv.

Decisions where §3 left a choice:

1. **One primitive in `crates/app/src/file/`,** taking bytes. Documents and
   settings both call it. The BOM, and anything else about the document's
   bytes, is decided before the call, not inside it.
2. **Durability, per platform, stated.**
   - Everywhere: `write_all`, `sync_all` on the temp file, then `rename`.
   - Unix: fsync the directory, and copy the target's mode onto the temp
     file before any byte is written, so there is no window in which it is
     readable by others.
   - Windows: there is no directory fsync, and permissions are inherited
     (§4.3). This is written in the code and the docs, not skipped silently.
3. **Symlinks are followed:** resolve the target, put the temp file beside
   the real file, and the link survives. **Hard links are not preserved.** An
   atomic rename makes a new file, and preserving the link would mean writing
   in place, which is exactly the power-loss risk this RFC removes. Atomicity
   wins. `known-limitations.md` says a file with several hard links becomes
   separate after a save, and that extended attributes are not carried over.
4. **Temp names:** unique in the target's directory, made from the full file
   name plus a random or process-unique suffix. They are created with
   create-new semantics, so an existing file is never reused, and removed on
   every failure path.
5. **Paths are `PathBuf` from argv to save.** `args_os()` is read at startup.
   `StartupArg`, `OpenOutcome`, the session's file identity and the save target
   carry the path; a lossy string exists only for display. **Recent files:**
   TOML strings must be UTF-8, so a path that is not valid UTF-8 is not added
   to the recent list. It still opens and saves at its own path, and
   `known-limitations.md` says so.
6. **External changes are detected by content, not by time.** omriss keeps a
   hash of the bytes it last read or wrote. Before a save, the file on disk is
   read and compared. A difference means another program changed the file,
   whatever its timestamp says. Files are bounded by item 8's ceiling, so the
   read is bounded too. The `mtime` check goes.
7. **Reload is offered, and it can be undone.** The dialog adds "Reload from
   disk". It is never the default: focus starts on the safest choice
   (RFC-060 §9.3). Reload replaces the document as **one undo step** and marks
   it saved as the disk has it, so Ctrl+Z returns the user's unsaved text and
   nothing is lost. The dialog says this in words.
8. **The size ceiling is set from a measurement.** It is not guessed. The dev
   team measures opening and one edit for Markdown and JSON at 10, 50 and
   100 MB: time and peak memory, release build. The architect sets the
   ceiling from the numbers. Above it, opening produces RFC-052's `TooLarge`,
   said through RFC-073's typed failure ("too large to open safely", with the
   limit in it). The open path stops copying the bytes twice.
9. **NFR-REL-003** is stated as what is now guaranteed, per platform, in
   `docs/src/source-preservation.md`'s saving section.

## 8. Decisions on PR 1 (2026-11-28)

Accepted. One durable write serves documents and settings. A forced failure at
each step is tested to leave no temporary file and the old file intact. A
mutation check broke nine guarantees, and each one made a test fail. A guard
covers all four crates. The Windows build is clean under `-D warnings`, which
also caught a real CI failure before it happened.

The dev team's calls:

1. **A dangling symlink creates its target**, as the shell does. Accepted.
   PR 3's content check catches a target deleted after opening, before any
   save.
2. **Reversed: a directory-sync error must not say the save failed.** The
   rename has happened, so the file holds the new text, and "could not save"
   would be false. That is the one thing a message here must not be. A save
   whose directory sync fails is **saved, with a warning**: the document is
   marked saved, and the status says, in both locales, that the file was saved
   but the disk did not confirm it, and that if this repeats the disk should be
   checked. This needs a typed outcome, not a reused failure key. It is done
   first in PR 2.
3. The guard is wider than asked. Accepted.
4. Ownership is not carried over, and that is documented. Accepted.
5. All temporary names taken maps to `error.save_failed`. Accepted.
6. Leftover `*.tmp.omriss` files from older versions are left alone.
   Accepted: omriss does not delete files by pattern.

## 9. Decisions on PR 2 (2026-11-28)

Accepted.
- A save the disk did not confirm is **saved, with a warning**. It is a typed
  `Durability`, and the status says it in both locales. The Japanese reads
  naturally.
- Paths are the file's own bytes from argv to the save. The release build was
  launched on `caf\351-\377.md`: it does not crash, it saves to the same
  name, and it keeps that name out of the recent list. The old build panicked.

- **The warning is a status today.** RFC-080 §5.4 rule 8 (0.19.0) moves
  messages that need action beside the work, and keeps them until dismissed.
  This warning is one of them, and RFC-080 lists it.
- `file_name()` was removed in favour of `file_path()`, and `window_title`
  takes a path (public `omriss-ui` API, used only here). Accepted.
- **Platform skips.** Two tests that exist only on platforms whose file names
  cannot hold arbitrary bytes are compiled there as named `#[ignore]`
  placeholders. They do not exist on Linux. RFC-070's "no `#[ignore]`"
  check means **no `#[ignore]` on a test that can run on the platform
  running it**, and these satisfy that.

## 10. Decisions on PR 3 (2026-11-28)

Accepted.
- Changes are found by content. The GUI run rewrote a file with the same
  size and the same mtime, and the change was detected.
- Reload is one undo step. After Ctrl+Z the next save asks again, because the
  disk stamp follows the undo history (`disk_sync.rs`). That was the part that
  needed care, and it is argued and tested.
- The Japanese reads naturally.

The dev team's calls: all five accepted.
- A hash, not a second copy of the file.
- A deleted or unreadable file counts as changed.
- No structure notice after Reload.
- The reload records live in the session.
- The dialog order.

**The RFC-071 guard exception is accepted as built.** It lists exactly one
unbracketed call in `disk_sync.rs`, with its reason, and the file must not
also hold a bracket. Bracketing the call and discarding the result would
satisfy the guard and mean nothing.

**Found in the screenshot: the destructive button is drawn as the primary
one.** In *File Changed on Disk*, Overwrite is the filled blue button, and
Overwrite is the one choice whose loss Undo cannot repair. Focus starts on
Cancel, but the eye goes to the blue button. The rule for every dialog: **a
choice that can lose the user's text, or another program's text, is drawn as
danger (`btn-danger`) and is never primary. Primary is only ever a safe
choice.**
- Overwrite becomes danger.
- *Unsaved Changes*' Discard becomes danger; its Save stays primary.
- Confirm-delete already follows the rule.

A level-2 test over the dialogs pins it. This is done first in PR 4.

## 11. The ceiling, from the measurements (2026-11-28)

PR 4 so far is accepted.
- The dialog rule is in, with a test that makes every new primary button be
  classified.
- The double copy on open is gone. It lowers the memory at the moment of
  reading and not the overall peak, and the dev team said so.

The numbers (Linux, release, one dense JSON shape of about 60,000 nodes per
MB):
- **Markdown costs about 5× its size.** At 100 MB it opens in 0.9 s, uses
  0.5 GB net, and an edit plus a save takes under 1 s.
- **JSON costs about 40× its size**, roughly 700 bytes per node. At 100 MB it
  opens in 6–7 s, uses 4.2 GB, and stalls 3 s on every edit while the map
  rebuilds.

**The cost is per node, not per byte.** A file of tiny values (`[1,2,3,…]`) has
one node per two bytes, so any byte limit loose enough for real JSON lets a
pathological file exhaust memory. One limit cannot do both jobs. **There are
two, each guarding what it can measure:**

1. **A byte ceiling of 100 MB, for every file, checked before reading**
   (`metadata().len()`, in `open_markdown_path`). Every way into a document
   goes through it: Open, recent files, the command line and Reload. A file
   above it costs nothing and is refused with
   `OpenFailure::TooLarge { limit }`: *"This file is larger than 100 MB, the
   largest omriss opens safely."* It is the cheapest format's measured,
   comfortable end. There is no data above it, and nobody has asked for more.
2. **A structure ceiling of 1,000,000 nodes, enforced while the structure is
   built.** The JSON scanner counts values and stops at the limit, so memory
   is bounded during parsing, not after. The adapter returns the
   `StructureErrorKind::TooLarge` that RFC-052 defined and nothing produced
   until now. The file then opens exactly as an unreadable one does
   (RFC-085 §3.4): in plain file text, with the Document Map saying why, in
   its own sentence: *"This file has more than 1,000,000 items, too many to
   show as a structure. You can view and edit its text in Plain file
   text."* At the measured rate that is about 16 MB of dense JSON:
   0.7 GB, and under half a second per edit. It is far less for files of long
   values. Markdown at 100 MB has 365,000 nodes, so it never reaches it.
   **Core changes for this**: the limit is a public constant beside
   `StructureErrorKind::TooLarge`, so the UI's sentence states the same number.

Both limits are constants in one place each, with the reason beside them.
They are not settings: a limit a user can raise is a limit that does not
protect.

**Measure before building on item 2's fallback.** Plain file text shows the
whole text, and nobody has measured it at 100 MB. Measure opening it,
scrolling, and committing an edit from it, for a 100 MB file, in the GUI. If
it is not usable, stop and report: the byte ceiling then comes down to where
it is usable.

The one second copy of the text (`SavedFingerprint`, RFC-069 §2.3) stays.

## 12. Plain file text at size, and a possible lost edit (2026-11-28)

The dev team stopped at §11's measurement, as told.
- **Reading is fine at 100 MB:** 7.9 s to appear, then it scrolls.
- **Editing is not usable even at 10 MB.** The text area is controlled, so
  every keystroke sends the whole text to Rust and back: 2.2 s per keystroke
  at 10 MB, 13.7 s at 100 MB.

**First, a possible defect of the worst kind.** At 10 MB and above, a
character typed in plain file text and saved with Ctrl+S was not in the file,
while the status said "Saved". It is not yet known whether the character was
lost or never reached the text area under multi-second keystrokes.
**Task 030 investigates it before anything else in this RFC. Until it is
understood, it blocks the 0.18.0 tag**, because RFC-076's editing is new in
0.18.0.

**Decisions:**

1. **The byte ceiling stays at 100 MB.** It guards reading, and reading is
   fine. Lowering it to suit editing would refuse files the structured views
   open well.
2. **Plain file text gets an editing limit, a third number** (§12 option A).
   Above it the view is read-only, and in place of Edit it says why, in words:
   too large to edit here, and the file is not changed. The number is the
   largest size at which a keystroke still feels immediate, from Task 030's
   sweep. The architect sets it from that sweep. It is a constant with its
   reason, like the others.
3. **The node ceiling's sentence is true for every file it is shown for.** It
   says the text can be *viewed* in plain file text, and edited there only
   when the file is under the editing limit.
4. **A cheap editor, so that large files become editable, is 0.19.0's.** That
   needs a text area that does not send its whole value on every keystroke,
   and no whole-source copy on every render. It belongs to the large-structures
   design (RFC-086 §5) and is not built in 0.18.0.

## 13. Task 030's answer (2026-11-29)

The lost edit was real. It is not specific to plain file text, and it is not
a matter of speed. Any text area holding more than about 624 KB loses its
input, because the Dioxus interpreter's event encoding throws in the page.
That is **RFC-088**, taken into 0.18.0 by the owner.

PR 4's ceilings wait for it. §12.2's editing limit is then set from the
keystroke cost, since loss no longer sets it.

## 14. The editing limit's rule (2026-11-29)

RFC-088 fixed the loss, so the editing limit for plain file text is about
speed alone. **The rule, not a guessed number:** the limit is the largest
measured size at which one keystroke, from input to idle, takes **at most
100 ms**. That is the threshold at which a response feels immediate. It is
rounded down to a round number. The dev team measures with the patched
interpreter and the guard's reporting in place, at 0.5, 1, 2, 5 and 10 MB,
then applies the rule and builds the limit (§12.2) without stopping. The
report gives the sweep and the number it produced.

## 15. Accepted (2026-11-29)

- **The editing limit is 1 MB**, by §14's rule: a median of 80 ms per
  keystroke at 1 MB, and 110 ms at 2 MB. The sweep is Linux on one machine.
  RFC-088's check J on Windows will show whether Windows needs a lower figure.
- **Memory is bounded while parsing:** a 20 MB file of tiny values peaks at
  113 MB.
- **MB is decimal** (100,000,000 and 1,000,000 bytes), as file managers on
  Linux show sizes. Accepted.
- **A section or a JSON value has no editing limit.** Plain file text is
  limited because the structured views remain for editing a large file. A
  limit on sections would leave a large section with no way to edit it at
  all. A 10 MB section is slow (about 0.6 s per keystroke) but correct, now
  that RFC-088 guards it. The cheap editor of 0.19.0 is the answer to the
  slowness.
