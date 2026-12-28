# RFC-093: The Save Off the Window's Thread

**Project:** omriss — Omriss Editor
**Milestone:** 0.20.0 (M17), carried from 0.19.0 (RFC-090 §23, decision 4)
**Status.** Proposed: the investigation is ordered; the design follows from it
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, QA engineer
**Depends on:** RFC-068 (durable writes), RFC-090 (the page owns a field while it is typed in)
**Related RFCs:** RFC-060 (live region), RFC-069 (the window-close guard, not possible today), RFC-088

---

## 1. The problem

A save holds the window's thread through the durable write: the temp file,
`sync_all`, the rename, and the folder's fsync on Unix
(`crates/app/src/file/durable_write.rs`). That was measured at up to 2 s on an
ordinary desktop disk (RFC-090 §23).

During that time no key is lost (RFC-088, RFC-090), but the window does not
draw. A reader may take a frozen window for a hang. Nothing misleads in the
result, but the pause does.

## 2. What must stay true

- **The draft and the saved text are one pair.** "Saved" is said only for the
  exact text that reached the disk. Text typed during the write stays unsaved,
  and is shown as unsaved.
- **RFC-068's guarantees do not weaken.** Write, flush, rename, then the folder's
  fsync. A failure at any step is reported with the same typed outcome, and
  nothing on disk is half written.
- **One save at a time per file.** A second save while one is running neither
  races it nor is dropped silently.
- **Closing the window during a save** must not leave a half-written file.
  This is already true: a durable write is atomic by rename. What the user is
  told is part of the design.
- **Nothing new is said in words a person cannot act on** (RFC-060 §5).

## 3. The investigation (ordered 2026-12-28)

The dev team reads the code and measures. It does not design. It reports:
1. **The save path today**, end to end: every caller of the durable write (Save,
   Save As, and any other), the thread each runs on, and where "Saved" and the
   dirty state are set.
2. **What Dioxus 0.7.9 desktop offers** for work off the window's thread that
   reports back to it: `spawn` with a blocking task, `std::thread` with a channel
   into a signal, or another way. What each does to the window's event loop on
   WebKitGTK and on WebView2.
3. **How the draft/saved pair is held today**: which value is the "saved" text,
   and when it is compared with the field (RFC-090's commit points).
4. **What else touches the file during a save**: the reload and changed-on-disk
   checks, the recent-files store, and the settings store, which also writes
   durably (`storage/settings/store.rs`).
5. **A measurement**: the window's frame gaps during a save, today, on the
   harness's slow-save build (`--slow-save 2000`, RFC-090 §23). That is the
   number the design must change.

The design (§4 onwards) is written from that report.
