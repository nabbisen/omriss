# RFC-093: The Save Off the Window's Thread

**Project:** omriss — Omriss Editor
**Milestone:** 0.20.0 (M17), carried from 0.19.0 (RFC-090 §23, decision 4)
**Status.** Proposed: designed (§4, 2026-12-29); PR 1 ordered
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

The design (§4) is written from that report.

## 4. The design (2026-12-29, from the investigation; review 146)

The facts are the dev team's report:
`.git-exclude/review-request/093-save-investigation/README.md`.
On the slow-save build, the window drew nothing for the whole 2 s hold,
three times out of three, by every measure. On a fast disk the gap is 0 to
155 ms. `write_durably` is pure and `Send`. Dioxus 0.7.9 desktop runs a
multi-thread tokio runtime, and a `spawn`ed task's continuation resumes on
the window's thread.

**Chosen: B.** The file work runs in `tokio::task::spawn_blocking`, awaited
in a `spawn`ed task. Every change to the session and the screen happens in
the continuation, on the window's thread.
- **A is rejected:** it is today's freeze.
- **C is rejected:** it needs a wake-up that B gets from tokio for free.
- **D is rejected:** it would move session changes off the thread and make
  the session sync. That is a larger change for nothing gained.

### 4.1 The job, and what stays on the thread

- **On the thread, as today:**
  - the read-back gate (RFC-088) and `commit_pending`;
  - Save As's dialog, which is a native modal;
  - then taking `(path, revision, text, bytes, disk_stamp)` by value.
- **Off the thread, as one job:** the changed-on-disk check (the whole-file
  read and the stamp comparison), then `write_durably` if the file is
  unchanged.
  - Moving the check in with the write takes the large read off the thread.
    It also narrows the window between check and write.
  - "Overwrite" in the changed-on-disk dialog runs the same job without the
    check, as it does today.
- **The result** is `Changed`, or `SaveOutcome` as today. It reaches the
  continuation, which does what `finish_save` and `apply_save_outcome` do
  now, or raises `Modal::ExternalModified` for `Changed`.

### 4.2 The draft and the saved text stay one pair

- `mark_saved` takes the `(revision, text)` **that the job was given**, not the
  document's text when the job ends. Text typed, committed or undone during
  the write leaves the document dirty after "Saved", as it must.
- `set_disk_stamp` takes the written bytes' stamp, as today.
- A test types during a slow write and holds:
  - the file has the text before the typing;
  - the document is still unsaved;
  - a second save writes the rest.

### 4.3 One save at a time, and a save asked during one

- A window has at most **one job in flight**.
- **Save or Save As during a job is remembered, not dropped and not run at
  once.** At most one follow-up waits. When the job ends, the follow-up runs
  with the text as it then is, through the whole path again (gate, commit,
  check against the new stamp).
  - A second request while one is already waiting adds nothing.
  - A failed or cancelled job drops the follow-up, and the status line says
    why the first one failed. A save made after a failure must be the user's
    choice.
- **Open, New, Open recent and Reload during a job wait for it**, then run as
  they would. The document is never replaced under a job whose continuation
  has not run.
- The unsaved-changes dialog's "Save, then Open/New" goes on from the
  continuation:
  - **Saved** and nothing unsaved: it goes on;
  - **Failed or Cancelled**: it stays, and the status line says why.
  
  It no longer reads `has_unsaved` on the line after the call.

### 4.4 What the user sees

- The unsaved mark stays until "Saved" arrives, and then follows §4.2.
- **"Saving…"** appears in the status line **only if the job has run for 250
  ms** (a new key, English and Japanese). A save on a fast disk shows nothing
  new. It is polite in the live region, and "Saved" replaces it.
- Typing, scrolling, the Map and every other command go on during a job,
  apart from those §4.3 makes wait.

### 4.5 Closing the window during a job

dioxus-desktop cannot refuse a close (RFC-069). So the close handler,
which already runs on `CloseRequested` to save the window state, **waits for
the job in flight**: a completion signal (a `std` condvar or channel),
bounded at 30 s.
- The file is then whole, old or new, and the job's temp file is gone, as
  it is after any finished `write_durably`.
- **The dev team first verifies that the handler runs, and can block, before
  the process ends**, on WebKitGTK and on WebView2. If it cannot, they stop
  and report.
- A kill (not a close) during a write leaves a `.tmp` beside the file, as
  today. That is out of scope.

### 4.6 The settings store's writes (PR 2)

The settings store is the durable write's second caller, on the thread:
- every setting changed;
- the recent files on open;
- the window state after a resize and on close.

On a slow disk it holds the window as a save does. **PR 2** moves it to one
ordered writer, off the thread:
- requests are written in order, and the latest value wins when several
  wait;
- the store's re-read before each write stays in the writer;
- the close waits for it as in §4.5.

PR 2 follows PR 1 and is designed against PR 1's code.

### 4.7 Validation

- **Level 2 (components):**
  - typing during a slow job (§4.2);
  - a follow-up save (§4.3);
  - Open and New waiting;
  - the unsaved dialog going on from the continuation (Saved, Failed and
    Cancelled);
  - `Changed` raising the dialog;
  - "Overwrite" without the check;
  - no "Saving…" before 250 ms.
- **Linux GUI**, `measure-save-frames.sh` on the slow-save build (a 2000 ms
  hold): **the longest frame gap during a save is under 100 ms** (the
  control is 26 ms). The file holds the text, and a close during the hold
  leaves the file whole with no temp file. Red on today's build (2021 ms).
- **Windows** (RFC-091 §3.2): the same slow-save build on `windows-latest`.
  UI Automation is asked about the window through a save; the longest gap is
  under 250 ms. Red on today's build.
- Mutations for §4.2 (marking the current text), §4.3 (running at once,
  dropping, running after a failure) and §4.5 (not waiting), each caught.

### 4.8 Acceptance criteria

1. A save on a slow disk does not stop the window drawing, on Linux and
   Windows (§4.7).
2. "Saved" is said only for the text that reached the disk. Text typed during
   the write stays unsaved (§4.2).
3. No save request is lost or run twice at once (§4.3).
4. Closing during a save leaves the file whole and no temp file (§4.5).
5. RFC-068's write, failure words and outcomes are unchanged.

## 5. PR 1 accepted; PR 1b ordered (2026-12-29)

**Accepted:** `661438c`, `624873b`, `9a3b167`, `7f905f9`, `b902ced`,
`f35dfd6`, and the `save` row of `2472ac0` (review 148).

§4.5 was verified first, on both systems:
- the close waits: the process ended 1296 ms after the close (Linux) and
  1233–1276 ms after it (Windows), and the file was whole;
- without the wait, it ended in 78 ms and 71 ms, and the write was cut.

The checks:
- **Linux:** the longest frame gap was 19 ms, against 2014 ms on the build
  before.
- **Windows:** the slowest of 194 clicks was answered in 52 ms, against
  1941 ms on the build before.
- **Level 2:** 16 tests, 15 mutations caught.

The Windows check was rebuilt twice, each time because a run showed it
would have passed a broken build: the window's pump answers while the
application is held. That is the review working.

**Decided:**
1. **Save As replaces a waiting Save.** The RFC's "a second request adds
   nothing" was meant for a repeat. A Save As asked after a Save is a
   different request, and dropping it silently would mislead. A Save asked
   behind a waiting Save As adds nothing: the Save As saves the text.
2. **Open-like requests during a job: the last one asked for runs.**
   Accepted.
3. `CLOSE_WAITS` (30 s) and `SAYING_AFTER` (250 ms) as constants: accepted.
4. **`windows-save-gap.yml` must not rot.** Besides the manual run, it runs on
   every push to `main` that touches the save path:
   - `crates/app/src/shell/save_flow.rs`;
   - `crates/app/src/file/`;
   - its own scripts and workflow.
   
   A check that never runs proves nothing. It cannot gate the release: the
   release's binary is not slowed.
5. "Saving…" is interface text alone: accepted.

PR 1b: decision 1 with its mutation, and decision 4. PR 2 (§4.6, the
settings writer) follows; it is ordered with this.

## 6. PR 1b and PR 2 accepted (2026-12-29)

**Accepted:** `72275e9`, `20913eb`, `b7af0c8` (review 151).

- **PR 1b.** The follow-up is `follow_up.unwrap_or(false) || force_new_path`,
  so a Save As replaces a waiting Save and a Save behind a Save As adds
  nothing. Both mutations are caught.
  `windows-save-gap.yml` runs on pushes to `main` that touch the save path.
- **PR 2 (§4.6).** The settings store's write is split into three steps:
  `begin`, then `WriteJob::run` (off the thread, re-reading the file), then
  `finish`. Changes are numbered and applied in order. Changes made during
  a write become one next write, and none is taken back. The writer holds
  the same gate as the save, so the close waits for both.
  - After the wait, the close writes the window's state at once. A task
    started from inside the close handler would never run.
  - If the wait runs out, the file is not written a second time.
  - **Level 2:** 10 tests and 11 mutations; the two that survived the first
    set got tests.
  - **Linux:** hiding the Map on the slow-save build holds the window for
    18 ms, against 2023 ms on the build before. A close during the write
    waits, and leaves whole TOML with no temp file.
  - **Windows:** the slowest of 230 clicks is answered in 40 ms, against
    2061 ms on the build before.
- **Windows twin of a close during a settings write:** not added, accepted.
  The settings job holds the same gate that PR 1's Windows close test
  proved, and Level 2 and the Linux check hold the job to that gate.

RFC-093 is built. It moves to `done/` when the tag ships it.

## 7. Open: an unfinished save (2026-12-30; review 164)

Task 033 measured what a crash between a save's write and its rename
leaves:
- **the document is unchanged**;
- a **hidden** `.<name>.omriss-<pid>-<n>-<hex>.tmp` is left beside it, which
  omriss never removes.

**That file holds the text the person was saving.** It is newer than the
document, and after a crash it may be the only copy of their last changes.

**Decided now (the principle):**
- **omriss never deletes such a file silently**, and never puts it in place
  of the document by itself.
- Sweeping stale temporary files at the next save would destroy the newest
  copy of the person's work.

**To be designed:** recovering an unfinished save, after RFC-080 §15.1
item 4 gives messages that wait a place beside the work.
- On opening a document, omriss finds its own unfinished save: our name
  pattern, a process that is no longer running, and older than any save in
  flight.
- It says so, with the time, and offers to open that text as a new
  document (to compare, and to save over the document if wanted) or to
  remove it.

Until then `known-limitations.md` says what the file is and that it may
hold the latest changes.
