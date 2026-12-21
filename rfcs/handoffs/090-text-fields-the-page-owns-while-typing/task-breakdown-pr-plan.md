# RFC-090 — Task Breakdown and PR Plan

Related RFC: `../../proposed/090-text-fields-the-page-owns-while-typing.md`

Lifecycle status: inherited from RFC-090.

Constraints:
- RFC-088's ledger, the commit gate and its tests are unchanged.
- Undo and redo behave exactly as 0.18.0 E.1 defines.
- Page scripts are constants; data goes through the eval channel. The eval
  guard holds.
- `omriss-core` is unchanged.

## PR 1 — the mechanism, on the section body

- Find out how the field is created with its text, and check it: is
  `initial_value` applied once at creation? Is it ever written again when
  the component is reused for another section? Answer from the
  interpreter's code and with a probe, before building on it.
- `show_text(field, text, caret)`: one constant script, the data through the
  eval channel.
- The external sources for the section body, listed by construction (every
  writer of the draft other than `oninput`). Each one goes through
  `show_text`.
- **Proof first, on this one field:** the 0.18.0 failing case (slow machine,
  caret at the start, 40 and 60 ms): 0.18.0 fails, and this build has zero
  lost and zero misplaced letters.

## PR 2 — every field

- The other seven (§3.5). The short fields have the same mechanism, not a
  variant of it.
- Source tests:
  - no `value:` on any field omriss edits;
  - no draft writer outside `oninput` and `show_text`.
- The external-source tests (§5), one per source, including:
  - undo and redo with typing not yet applied;
  - Reload after an external change;
  - opening another section with the same text as the last one (the
    equal-text case).

## PR 3 — the proof and the docs

- The full matrix (§5) on the fix, every cell zero, and the 0.18.0 build in
  the cells that failed, for comparison.
- **Run it without the owner's screen** if at all possible. `Xwayland` is
  installed: try a rootful `Xwayland` on its own display, and say whether
  WebKit renders and xdotool types into it while the session's screen is
  locked. Do not install anything with `sudo`. If no way works, say how long
  the run needs the screen. The architect will ask the owner once.
- Input method: with the owner's consent only. The architect asks; until
  then, the synthetic multi-character insertion stands in.
- `RELEASE_CHECKLIST.md`: one Windows step. Open a long section, put the
  caret at the start, type a sentence quickly; it is exactly where it was
  typed.
- CHANGELOG under [Unreleased], in plain words: what could happen, and when.
- Mutations (§5), each caught.

Gates, each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test
--workspace --locked` with its counts, `check-rfcs`, `check-input-digest`,
`mdbook build docs`, `check-workflows.sh`, the wasm32 build, and Windows
clippy `-D warnings`.

**PR 1–3 accepted and pushed (2026-12-04; RFC §8).**

## PR 4 — late typing (RFC §8.1) and the rest of §8.2

- Compare-and-write with Applied and Changed; field generations on the input
  reports; one field addressed by its identity.
- §8.1.2's three outcomes. The status message is in both locales, never
  blaming, and says the action can be pressed again.
- §8.1.4: the delay hook and the deterministic cases, for each class and
  each field kind; the mutations.
- `scripts/gui/lib.sh`: the private Xwayland as the default mode (§8.4).
  Every existing script runs in it. Say which ones, if any, cannot.
- §8.2.5: the input method on a private D-Bus and fcitx5, or why not.
- §8.2.6: the cost table against 0.18.0.
- CHANGELOG checked against the late-typing behaviour.

Report: `.git-exclude/review-request/090-fields-2/README.md`

**PR 4 accepted and pushed (2026-12-05; RFC §9).**

## PR 5 — RFC-088's scripts acknowledged; the Windows Japanese step

- `READ_SCRIPT` and `DEADLINE_SCRIPT` keep their channel until omriss
  acknowledges the answer, by the same mechanism as the write script (one
  mechanism, not a copy). Test: a collected channel no longer turns an
  arrived input into a refusal. Mutation: the acknowledgement removed.
- `RELEASE_CHECKLIST.md`, the owner's Windows minute (RFC §9.4): with the
  Japanese input method, start a word at the start of a section, convert,
  press Ctrl+S, and type on. The text is whole and in place. One numbered
  step, its expected result, and nothing to set up.

Report: `.git-exclude/review-request/090-fields-3/README.md`

**PR 5 accepted and pushed (2026-12-05; RFC §10).**

## PR 6 — the Windows checks by machine (RFC §11)

The owner's Windows hand steps are withdrawn. The same checks run on
`windows-latest`, every release, with no one at a keyboard.

- **Where:** a reusable workflow (`workflow_call` and `workflow_dispatch`).
  `release.yml` calls it, and nothing is published unless it passes. It tests
  the release binary that ships, built under `release-facts.sh toolchain`'s
  comparison, or a byte-identical one. Say which.
- **How:** real key events (`SendInput`) into the running app, not scripts
  run in the page. Results are read from the saved file's bytes. Status
  messages are read through UI Automation. A screenshot of each check is
  uploaded as an artifact. Use PowerShell and what Windows ships, and add no
  crate dependency. The runner is disposable, so `scripts/gui`'s
  private-session rules do not apply there. Every launch uses a throwaway
  config directory.
- **Checks:** RFC §11 items 1–4, each with its expected result.
  - Item 1 runs idle and loaded: the app's affinity set to one core, with
    busy loops on that core, as in Task 031's slow machine.
  - Item 2 installs the Japanese input method on the runner.
  - Item 4 only if the runner's display language can be set for a fresh
    launch.
- **Proof it can fail:** run the job once on 0.18.0's binary. Item 1 must
  fail. If it passes, make the load heavier until it fails, and report the
  setting.
- **`RELEASE_CHECKLIST.md`:** "Check J, Windows", "Typing stays where it was
  typed"'s Windows steps, check H and step 22 say they are run by this job,
  and how to read its result. No step asks the owner to type. The owner's
  part is the authorisation and the Store submission.
- **What cannot be automated:** say which, and why it cannot. The architect
  decides; it does not go back to the owner as a hand step.
- No change to application code. If one seems needed, stop and report.

Gates: `check-workflows.sh`, `check-rfcs`, and the workflow green on `main`'s
candidate and red on 0.18.0's binary (both run links).

Report: `.git-exclude/review-request/090-windows-checks/README.md`

## PR 6, round 2 — make the checks run (2026-12-06)

PR 6 is pushed (`11f4b93`), with two fixes from the architect (`8f83f3f`: WebView2's `--force-renderer-accessibility` through
`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`, and a missing input-method override
that is no longer fatal). Four runs:

| Run | Binary | What happened |
|---|---|---|
| 47523091279 | main | the runner lost contact with GitHub during item 1; no log |
| 47523093968 | 0.18.0 | every item: "no 'Edit section text' in the window"; Japanese installed (TSF tip, not `E0010411`); `Get-WinDefaultInputMethodOverride` threw |
| 47530176974 | main | the same "no 'Edit section text'", with the accessibility flag |
| 47530179381 | 0.18.0 | the same |

What works: the window, its placement and the screenshot (the start screen
renders, 1024 × 720). The app never had the file's field found, so nothing was
typed. **No item has run yet.**

**You may push the branch `wip/windows-checks`** and run `windows-checks.yml`
on it (`gh workflow run windows-checks.yml --ref wip/windows-checks`, with
`-f binary-ref=0.18.0` for the red run). Read the runs and their artifacts
yourself. Do not push `main` or any tag. Delete the branch when the round is
done. The architect pushes the result to `main` after review.

1. **Diagnose first, by one run:**
   - what UI Automation sees below the window (control types, class names and
     names, a few levels deep);
   - the command line of the `msedgewebview2.exe` processes, to show whether
     the flag reached them;
   - a screenshot when a field is not found (did the file open?).
2. **Reading the page.** Keep UI Automation if it can be made to see the
   page: the flag, or the native `IUIAutomation` COM client instead of the
   managed one. If it cannot, read through WebView2's DevTools protocol
   (`--remote-debugging-port` on the runner): an element's rectangle, focus,
   and the status text. **Reading only.** The field is focused by a real
   mouse click (`SendInput`) at that rectangle, and every key is still
   `SendInput`. Report which, and why.
3. **The lost runner.** Find out whether item 1's load starved it. The load
   stays on the application's core, and the runner keeps a core of its own.
4. **Japanese:** the input method on the list is the TSF one
   (`{03B5835F-…}{A76C93D9-…}`). Activate that, not `E0010411`.
5. Then the decisive gate as before: green on `main`'s binary, item 1 red on
   0.18.0's. Give both run links.

Report: `.git-exclude/review-request/090-windows-checks-2/README.md`

**PR 6 accepted and pushed (2026-12-07; RFC §12).**

## PR 7 — the recorded findings (0.19.0 item 7)

Build this with RFC-078's Document Map work (0.19.0 item 6), after it.

1. **A row menu's failed operation (RFC §9).** A row menu focuses its node
   before the operation. If the operation is refused, the view stays on that
   node, though the document did not move there: the screen says something
   happened that did not.
   - **Design:** the view follows the document. After any operation from a
     row menu, refused or not, the view is re-synced to the document's
     current node. A refused operation says why in the status line, as it
     does today.
   - **Test:** for each row-menu operation that can be refused, the view's
     node equals the document's after the refusal.
   - **Mutation:** the re-sync removed.
2. **A read-back left waiting (RFC §10).** A read-back whose component leaves
   the screen before its answer leaves one script waiting in the page.
   - **Design:** when the component leaves, its pending scripts are released
     by the same `answer` mechanism, not a second one. The verdict is still
     not applied.
   - **Test:** unmount with a read-back pending; the page holds no waiting
     script.
   - **Mutation:** the release on unmount removed.
3. If either needs a Windows check (RFC-091 §3), add it to
   `windows-checks.yml`.

Report: `.git-exclude/review-request/090-findings/README.md`

## PR 7, round 2 (2026-12-08)

After RFC-078 round 2. Do RFC-090 §13 items 2–8.
Report: `.git-exclude/review-request/090-findings-2/README.md`.

## PR 7, round 3 (2026-12-08)

After RFC-078 round 3. Do RFC-090 §14 items 1–4.
The next Windows run also proves the `keydefaults` step still runs: the architect made a new window there a FAIL (RFC-081 §10).
Report: `.git-exclude/review-request/090-findings-3/README.md`.

## PR 7, round 4 (2026-12-08; before the 0.19.0 tag)

Do RFC-090 §15: §14.3 as decided (A, with C as fallback), then items 1–5.
Report: `.git-exclude/review-request/090-findings-4/README.md`.

## PR 7, round 5 (2026-12-09; before the 0.19.0 tag)

Do RFC-090 §16 items 1–5.
Report: `.git-exclude/review-request/090-findings-5/README.md`.

## PR 7, round 6 (2026-12-09; before the 0.19.0 tag)

Do RFC-090 §17 items 1–3.
Report: `.git-exclude/review-request/090-findings-6/README.md`.

## PR 7, round 7 (2026-12-19; before the 0.19.0 tag)

Do RFC-090 §18.
Report: `.git-exclude/review-request/090-findings-7/README.md`.

## PR 7, round 8 (2026-12-20; before the 0.19.0 tag)

Do RFC-090 §19.
Report: `.git-exclude/review-request/090-findings-8/README.md`.

## PR 7, round 9 (2026-12-20; before the 0.19.0 tag)

Do RFC-090 §20 item 2 (one mechanism).
Report: `.git-exclude/review-request/0190-last/README.md`.

## PR 7, round 10 (2026-12-21; before the 0.19.0 tag)

Do RFC-090 §21 (remove `section_from`).
Report: `.git-exclude/review-request/0190-final/README.md`.

## PR 7, round 11 (2026-12-21; before the 0.19.0 tag)

Do RFC-090 §22 (explain and fix the `reload` failure), and RFC-079 §12's Preview test.
Report: `.git-exclude/review-request/0190-reload/README.md`.
