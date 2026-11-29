# RFC-088: Text Area Input That Never Arrives

**Project:** omriss — Omriss Editor
**Milestone:** M13 — defect (0.18.0, taken by the owner on 2026-11-29 as a file-integrity exception, as RFC-084 was)
**Status.** Proposed — PR 1–3 (`85ce085`, `1ccf251`, `8a749d4`, `af037d0`) and PR 4 (`1bd802b`) landed; decisions in §9–§11; nothing left for the dev team. **Moves to `done/` when check J passes on the release candidate, Linux and Windows.**
**Document type:** Defect design
**Primary audience:** Architect, Rust developer, QA engineer
**Depends on:** RFC-059, RFC-060, RFC-076, RFC-084
**Related RFCs:** RFC-068, RFC-086

---

## 1. Summary

Once a text area holds more than about 624 KB, **what the user types never
reaches omriss**. The text is visible in the box, Save writes the old bytes
and says "Saved", and the box is then reset to the old text. Nothing tells the
user. 0.17.0 has it already, in the section editor. 0.18.0's plain file text
editing makes it easy to reach.

Measured by Task 030 (`.git-exclude/review-request/030-lost-edit/`), on
WebKitGTK 2.54.1 with Dioxus 0.7.9.

## 2. Cause

For every event, the Dioxus desktop interpreter running in the page encodes
the event's JSON as base64 with
`btoa(String.fromCharCode.apply(null, bytes))`
(`dioxus-interpreter-js` 0.7.9, `native.ts` `handleVirtualdomEventSync`, and
the same in `fetchAgainstHost`). An `input` event's JSON contains the text
area's whole value. JavaScriptCore's `apply` takes at most 638,550 arguments.
One byte more throws `RangeError`, the handler dies and the event is gone, so
Rust is never told.

- **The limit is in UTF-8 bytes of the event JSON.** Japanese text stops at
  about 210,000 characters (computed).
- **V8, which WebView2 uses on Windows, measures 125,110 arguments in Node.**
  So the Windows limit may be about 120 KB. This is an estimate, not yet
  measured on Windows.
- **Every text area is affected:** a section body, plain file text, the JSON
  value and raw-text editors, and a paste of more than the limit.
- The request header the base64 travels in carried 14 MB in WebKitGTK. Its
  limit in WebView2 is unknown.
- Upstream still has the line, as of 0.7.11.

## 3. Design: fix the cause, and never trust the transport alone

1. **The cause, fixed where it is.** omriss carries a patched copy of
   `dioxus-interpreter-js` 0.7.9 through `[patch.crates-io]`, under `vendor/`,
   with its licence. It has **one change:** the byte-to-string conversion is
   done in chunks, at both sites, in the built `native.js` and in `native.ts`.
   A script, run in CI, checks that the vendored crate equals the registry's
   0.7.9 except for that change, so nothing else can creep in. **Removal
   condition:** the first Dioxus release with the fix. The patch is dropped
   then, and the script fails if a version bump leaves it behind.
2. **The guard: no commit trusts the event stream alone.** At every point
   where a text area's draft is committed (save, leaving a view, navigation,
   the commit-before-anything of RFC-059/RFC-069), the page reports, for
   each mounted editable text area, its value's length and a hash of its UTF-16
   code units. The report comes through a constant script and the eval
   channel (RFC-060 §12: data as data). Rust compares that with the draft,
   using the same hash function on the draft's UTF-16 units.
   - **They agree:** commit as now.
   - **They differ:** the event was lost. omriss reads that text area's value
     through the eval channel and uses it as the draft. Then it commits, after
     checking the value against the reported hash.
   - **The read fails, or does not match:** the commit is **refused**. The
     user is told, beside the work and in both locales, that their latest
     typing has not reached omriss, that nothing was saved, and what to do
     (copy the text). **omriss never says "Saved" while an edit exists only in
     the page.**
3. **The draft is not reset over unread text.** A resynchronisation that would
   overwrite a text area whose value differs from its draft goes through the
   guard first, never around it.

## 4. Telling users

CHANGELOG, `Fixed`: in 0.17.0 and earlier, typing in a section or a value
holding more than about 620 KB (less on Windows) did not reach omriss. Save
reported success, and the typing was lost. Files were not damaged; what was
typed was not saved.

## 5. Upstream

The dev team drafts an issue with the minimal fix, for the owner to file from
their own account if they agree (owner, 2026-11-29). Nothing is posted by
anyone else.

## 6. Non-goals

- **A text area that does not send its value on every keystroke.** That is
  the cheap editor RFC-068 §12.4 gives to 0.19.0. This RFC makes input
  correct; it does not make large text areas fast.
- The editing limit for plain file text: RFC-068 §12. It is set after this
  RFC, from keystroke cost, because loss is no longer the limit.

## 7. Validation

- The vendored-diff check, and its break: change one more byte in the
  vendored crate, and CI fails.
- A GUI regression in `scripts/gui/`. An `input` event dispatched in the
  page on text areas of 1 MB and 5 MB, in plain file text and in a section,
  lands in Rust and in the file. Task 030's synthetic driver is the model.
- The guard is tested with the patch reverted, so that events are lost:
  - Save recovers the typed text through the eval channel, and the file has
    it;
  - with the eval read made to fail as well, Save is refused with the message,
    and the status never says "Saved".
- The hash agrees between JavaScript and Rust on ASCII, Japanese, emoji
  (surrogate pairs) and CRLF-normalised text, in the GUI.
- **The owner, on Windows:** a section of about 1 MB, type, Ctrl+S, reopen;
  the character is there.

## 8. Acceptance criteria

1. Typing in a text area of any size up to RFC-068's byte ceiling reaches
   omriss on Linux.
2. On any platform, an edit that does not reach omriss is either recovered or
   refused with a message, and never reported as saved.
3. The vendored patch is one change, checked in CI, with its removal
   condition.
4. The CHANGELOG tells users.

## 9. Decisions on PR 1 (2026-11-29)

Accepted.
- The vendored crate is the registry's 0.7.9 plus one recorded change.
  `check-vendored.sh` verifies the original's SHA-256 and requires the diff to
  match byte for byte. It enforces the removal condition through the lockfile,
  and its self-test catches seven kinds of drift.
- The crate's build script does not call `bun`, which was verified with a
  failing stub.
- The GUI regression passes at 1 MB and 5 MB in both editors. With the old
  line put back, it fails.

The dev team's calls:

- **Real keystrokes, not a dispatched event,** in the regression. Accepted:
  nothing has to ship inside the product to drive it, and it covers the path
  from key to file. Task 030's in-page probe stays the tool for finding the
  exact edge, and it is not a regression test.
- **The CHANGELOG entry** is accepted for now. PR 2 revises it for the guard,
  and PR 3 settles the Windows sentence once the owner has measured.
- `bytesToBinaryString` lives inside the interpreter's own module, and 8 KB
  chunks are far under both engines' limits. Accepted.
- **Accepted risk:** the crate's build script compares a `DefaultHasher`
  value. If a future Rust changed that hash, the build would fail loudly
  asking for `bun`. It would not fail silently. The removal condition ends the
  exposure.

The upstream draft (`.git-exclude/upstream/dioxus-event-base64.md`) was read.
It contains no private details, and it is ready for the owner.

## 10. Decisions on PR 2 (2026-11-29)

Accepted. In-page runs, with the interpreter's bug put back:
- a lost input is recovered quietly, or at Save, and saved;
- with recovery made to fail, the save is refused with the message, nothing
  says "Saved", and the box keeps the text.

Recovery works up to 100 MB (1.8 s). Every commit point is listed, and a scan
pins that each one passes the gate.

**Both of the dev team's design calls are accepted.** They are better than
§3.2 as written.

1. **The report travels in order with the event,** as a tiny event to a
   hidden element (`type="hidden"`, outside the accessible tree) before the
   real event. It is not asked for at commit time. Every commit point is
   synchronous, and an eval answer has no order against the keystroke before
   it. §3.2's version would have lost exactly the case "type, then Ctrl+S at
   once".
2. **A loss is healed early and quietly,** 300 ms after the last input. Any
   render applies a text area's `value` from the draft, so a render during a
   lost input wiped the box. That hazard is older than this RFC, and it is
   why Task 030's box reset after "Saved". The rule is pinned: no component
   that holds a draft text area may read the ledger.

The cost of reporting is about +15 ms per keystroke at 1 MB and +77 ms at
10 MB. It is weighed in RFC-068 §12's editing limit.

Behaviours accepted:
- refusals repeat until the user copies and discards;
- the guard is blind, not wrong, if its page script is missing. The GUI
  regression on the release candidate is what proves it runs, so it is in the
  checklist.

**PR 3 also fixes a pre-existing untruth the dev team reported.** The Writing
Area's footer says "Saved" while typed text is pending and not yet committed.
The rule for every saved/unsaved indicator (footer, status line, toolbar dot,
title): **nothing says "Saved" while anything is pending or the document
differs from the file.** One function decides it, and every indicator asks it.
How the pending draft and the unsaved document are *named* apart stays
RFC-080 §5.4 rule 1's, in 0.19.0.

**The real-keystroke regression has not run on the final code.** niri reported
no focused window. It runs on the release candidate, before the tag:
`bash scripts/gui/regress-large-input.sh 1 5`, and the refusal variant on a
scratch build.

## 11. Decisions on PR 3 (2026-11-29)

Accepted.
- **One rule decides "saved"** (`is_unsaved`), and every indicator asks it,
  with mutations caught.
- Check J is in the checklist, and real keystrokes on the final code passed:
  the fix itself, recovery, and refusal.
- **Found and fixed by the dev team:** after Save in the unsaved-changes
  dialog, a *refused* save let a waiting Open or New go on over the text. That
  was older than RFC-088. It now asks the one rule.

**PR 4, two corrections from the screenshot:**

1. **The status bar's path keeps its file name.** The new ellipsis cuts the
   *end* of the path, which is the file name, the one part that identifies
   the file (`/tmp/claude-1000/-home-nabbisen-Deskt…`). The directory part
   gives way, and the file name is always shown whole. Do it with two spans,
   not a `direction` trick (RFC-082). The full path stays in the accessible
   text.
2. **The recovery message says what to do in words:** *"Your latest typing had
   not reached omriss; it has now been recovered. Please repeat your last
   action."* "Do that again" did not say what "that" was. The Japanese
   ("もう一度操作してください") already says it.
