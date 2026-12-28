# Roadmap

The authoritative roadmap, milestone definitions (M0–M15), and theme
breakdown live in the design documents:

- RFC index: [`rfcs/README.md`](rfcs/README.md)
- Lifecycle policy: [`rfcs/done/000-rfc-lifecycle-policy.md`](rfcs/done/000-rfc-lifecycle-policy.md)

Status snapshot (**v0.19.0 released 2026-12-26**, through the release pipeline with no hand step after the tag; **0.20.0 started 2026-12-28**; both scopes are below, 0.19.0's first):
0.18.0's scope — items 1–14 below and the two stretch items, RFC-072 and RFC-068 —
is done, with RFC-078 moved to 0.19.0 (item 2 was withdrawn, and the window-close
guard of item 5 left the scope; both are recorded where they are listed). At
v0.17.0: RFCs 000–067 were implemented;
M0–M12 themes are complete. The desktop MVP runs on
Linux/macOS/Windows (the desktop shell requires platform WebView libraries to
build — see `PLATFORMS.md`). The outline/tree UI uses `dioxus-swdir-tree`.

**M10 (UI role separation) is complete.** RFC-048 through RFC-051 shipped in
v0.16.0 with explicitly deferred residual scope; RFC-062 (crate package name
exchange) shipped in v0.17.0. Each carries its
deferral list in its Status field.

**M11 — Format Adapter Foundation is complete.** RFC-052 (policy) and RFC-053
(the adapter boundary in `omriss-core`) are implemented on `main`.

**M12 is under way. JSON is done** — RFC-054 is implemented on `main` across ten
commits: `.json` files open, navigate, and edit, with byte preservation proven
per value and Markdown behavior unchanged throughout. RFC-063 (a command-line
file argument) was added mid-sequence so rendering could be verified without
synthetic input. Each RFC's Status field records what was deliberately left out.

## 0.17.0 — released 2026-11-03

JSON editing (RFC-052/053/054), a command-line file argument (RFC-063), and the
hardening that made them safe to ship: RFC-064 preview escaping, RFC-065
structural boundary integrity, RFC-066 property-based testing, RFC-067 §3.1's
structure cache. `omriss-core` and `omriss-ui` 0.17.0 are on crates.io under
the names RFC-062 settled; the Windows build ships as MSIX through the
Microsoft Store.

Four small fixes were taken after the feature work was "done" and before the
tag, then the scope was frozen. `RELEASE_CHECKLIST.md` carries the reviewer's
record of what was verified and what was not.

## 0.18.1 — released 2026-12-07

A correction release (owner, 2026-12-04):
- **RFC-090:** typing on a busy or slow machine lost letters. Proven on
  Windows by machine: 0.18.0 fails and 0.18.1 passes (RFC-090 §12).
- **RFC-089:** the third-party licence notices.

It also introduced the Windows checks that gate every release (RFC-090 §11).

## 0.18.0 — released 2026-12-04

**Theme: close what 0.17.0's own validation found.**

Every item traces to evidence this release produced — a smoke run, the
accessibility run, the property suite, the known-limitations audit, or an owner
decision taken during it. Nothing is here because it would be nice to have.
That rule is the scope's only defence when something else asks to join.

### Core

| # | Work | Why it is in, and why here |
|---|---|---|
| 1 | **RFC-075** component crate extraction | A pure move, cheapest while the tree is quiet right after a release. Everything below then lands in the new crate rather than being moved after it |
| 2 | ~~**RFC-064 H3** — wire the CSP~~ — **withdrawn, and not replaced** | Attempted 2026-11-04 and withdrawn (RFC-064 §9c): the policy leaves the window rendering, pixel-identical, and accepting no input, and `document::eval` is `eval`, so a third `unsafe-*` would be needed to keep every focus behaviour Task 019 and RFC-060 established. **This slot is empty on purpose.** The gap it was for is §9a's tracking pixel, now RFC-064 §9d's H4 and scheduled to 0.19.0 — the quick version of H4 was rejected for misleading a reader whose own image silently vanished |
| 3 | **RFC-071** structure-change warning | Blocks RFC-076, and closes the user-surprise half of RFC-066's P3. **Carries RFC-073 §4.1 (`t_args`) as its first PR** — its messages count things, `t()` cannot interpolate, and scheduling interpolation at item 9 was an ordering error |
| 4 | **RFC-076** editable plain file text | **Carries RFC-069 §2.1 as its first PR** — `commit_or_block` never resyncs the draft, so every navigation after a commit re-commits and pushes an undo record, and this feature's whole safety story is that undo works. **Moved up deliberately.** It replaces an entire document in one commit — the most dangerous thing in the backlog — so it takes the *most* exercise before the release ends, not the least. Its only hard dependency is RFC-071 |
| 5 | **RFC-069** §2.3–§2.5 — exact dirtiness, one commit path, typed structure requests | §2.1 landed with item 4. **§2.2, the window-close guard, leaves the scope:** dioxus-desktop 0.7.9 and 0.7.10 cannot veto a window close — the application's handlers run, then the framework hides or destroys the window unconditionally. A hide-and-reshow workaround would make the window vanish and reappear, and could leave unsaved work in an invisible process. The clean fix is one `WindowCloseBehaviour` variant upstream (RFC-069 §2.2) |
| 6 | **RFC-059** keyboard focus | §6.2a (a save stops the keyboard working), §6.2b (Ctrl+F never focuses its field), RFC-060's F-4 (focus restored nowhere after a dialog closes). The highest-frequency defect family in the product |
| 7 | **RFC-085** format-aware panes (RFC-067 §3.2's deferred scope) | A malformed `.json` is told "Add headings with # to begin organizing"; a JSON row highlights while the pane shows something else |
| 8 | **RFC-077** search covers heading text | The application shows a heading, then answers that the text is not there |
| 9 | **RFC-073 §4.3** (§4.1 lands earlier — see item 3) | `Permission denied (os error 13)` reaching the user violates RFC-060 §5. The typed `OpenFailure` needs interpolation, so those two travel together. **Lifecycle: RFC-073 then moves to `done/` with §4.2, §4.4 and §4.5 recorded as deferred in its Status**, the way RFC-067 handled §3.2 — otherwise it is a proposed RFC that is half built, which the folder-is-state rule has no answer for |
| 10 | **RFC-060 P-1 and P-2** | A screen reader entering the editor announces the document as **"Dioxus app"**, and two landmarks have no name at all. Both are small, both tell the user something untrue, and neither has the cross-repository problem that keeps F-1 out |
| 11 | **RFC-070** + **RFC-066 §3.1b's P4** | The one `#[ignore]`d property, and the rename/join byte invariant no property covers. Both small; both close test debt this release created |

### Added after the freeze — file integrity

| # | Work | Why |
|---|---|---|
| 12 | **RFC-084** line endings and separators in section edits | Editing a section in a CRLF file rewrote that section's line endings to LF — lines the user never touched — breaking the documented promise to keep line endings exactly as found. Shipped in 0.17.0. Taken in by the owner on 2026-11-26 under the same file-integrity exception 0.17.0 used for Task 023. **Widened the same day (§10):** a JSON string value lost its line breaks and had untouched escapes re-spelled on any edit; bare-CR files took LF. **PR 7 (§12):** renaming a section in a CRLF file turned its heading's ending into LF |
| 13 | **RFC-086** the Document Map's idle render loop and row lookup | Found by Task 029 (2026-11-28): the map re-rendered forever, taking a whole core idle on a large file and delaying every click; shipped in 0.17.0. A small fix in one file, taken by the owner's rule "if the fix is small it goes into 0.18.0". What remains (rows Dioxus can skip; the overview's thousands of cards) is a 0.19.0 design |
| 14 | **RFC-088** text area input that never arrives | Found by Task 030 (2026-11-28/29): typing in a text area holding more than ~624 KB (estimated ~120 KB on Windows) never reached omriss, and Save said "Saved"; shipped in 0.17.0. Taken in by the owner on 2026-11-29 as a file-integrity exception. A one-change vendored patch of the Dioxus interpreter until upstream fixes it, and a guard so no commit trusts the event stream alone |
| 15 | **RFC-089** dependency audit and licence policy | Found 2026-12-02: `cargo audit` reported 14 vulnerabilities and nothing ran either tool. Taken in by the owner as the last release gate. Licences: Apache-2.0 app; permissive and MPL-2.0 allowed; GPL/LGPL/AGPL never. CI runs cargo-deny and cargo-audit on every change and weekly. **After 0.18.0, first:** `rfd` 0.18 (clears three unmaintained zbus warnings; changes the file dialog) |
| 16 | **RFC-087 §6** hide the Document Map (the 0.18.0 slice) | The owner's idea of 2026-11-28, brought forward by the owner on 2026-12-03 to come before the Windows checks. The side-nav pattern (owner's choice, RFC-087 §8): "« Hide" in the map's header, and a full-height "» Map" strip while it is hidden; a Quick Actions command; remembered between sessions. The shortcut and the narrow-window panel stay 0.19.0 |

### Stretch — taken only if the core lands early

**RFC-072** (Linux artifacts) and **RFC-068** (durable file writes) were
taken and landed. **RFC-078** (setext H1/H2 level changes) moved to 0.19.0 by
the owner's decision of 2026-11-29: stop adding work, go to the release
candidate.

These are not core with an asterisk. Eleven items is at capacity for one
maintainer and one implementer, and a plan that lists fourteen while privately
expecting to drop three is not a plan — it is an overrun with a cover story.
None of the three has an observed user-facing defect behind it, which is what
makes them the right three to hold back.

If the core finishes early, take them in that order: RFC-072 first, because its
blocker is gone.

### Where the owner is needed, and when

0.17.0's pace was set by owner availability, not by code. Two points need it,
and they must not be the same point:

1. **Mid-release: a Windows check of the CSP alone.** Item 2's failure mode is
   a blank window. Discovering that during the final run would force a code
   change after the freeze, which is the one thing the freeze exists to stop.
2. **End: the reduced run (A–I)** against the release candidate.

### The scope freeze, and its one exception

The freeze applies from the start this time, not from the moment someone
notices the release is late. 0.17.0's freeze worked because it existed before
it was needed.

**One exception, stated now so it is not negotiated later:** if the CSP fails
verification, *unwiring* it is permitted at any point. Removing something
unverified is not the same act as adding something unverified, and only the
second is what the freeze forbids. Shipping the CSP unverified is never the
answer to a late release.

### Out of scope, with reasons

| Deferred | Reason |
|---|---|
| **RFC-074** Flatpak | Five gates (G1–G5) unproven and Flathub's review is an external queue. It follows RFC-072's assets rather than racing them |
| **RFC-055 / RFC-056** TOML, YAML | A third format before the second is polished repeats 0.17.0's sequence in a worse order |
| **RFC-057** tabs, **RFC-058** creation controls | Capability work, and this is not a capability release |
| **RFC-073** §4.2, §4.4, §4.5 | Plurals, screen-reader labels and locale persistence deserve a theme, not a squeeze |
| **RFC-060 F-1**, P-3, P-4 | F-1's Document Map tree semantics live in **`dioxus-swdir-tree`**, a different repository on its own cadence; scheduling it here would hide that dependency rather than manage it. P-3 and P-4 need a design pass the release has no room for |
| **RFC-061** | Needs participants, not code |

### What this release is, named honestly

**0.18.0 is a polish release.** RFC-076 is its only new capability. Everything
else makes what already exists behave the way the documentation already claims.
That is the right shape after a feature release whose own validation produced
this much — but it should be called what it is, so nobody opens the changelog
expecting a headline.

## 0.19.0 — scope (owner approval, 2026-12-04; revision approved 2026-12-07)

**The revision (2026-12-07).** Since the scope was approved, 0.18.1 shipped
items 1 and 7, and the owner set a rule the scope broke: "I don't have the
time to build a Windows environment and manually enter the keys each time it's
released" (2026-12-05). The scope gave the owner two Windows runs by hand. Now:
- every Windows check runs by machine (item 1a), as 0.18.1's typing checks
  already do;
- the release's last hand steps, crates.io and the Store, become one approval
  (item 1b);
- RFC-090's recorded findings take item 7's place.
Nothing else changes.

**Theme: M16, "Readable and operable" — after correcting what is wrong today.**

The rule is 0.18.0's: every item traces to a finding, and nothing is here
because it would be nice to have. Within that, the owner's philosophy sets the
order. What the shipped app gets wrong comes before what it does not yet do:
an obligation unmet, a privacy leak, settings lost without a word, a key that
does the opposite of its label, a command that does nothing. Then the
foundation. Then what stands on it, because a pass over the whole stylesheet
is safe only behind the check that proves it changed nothing.

### Part 1 — correct what is wrong today

Small and independent; each is its own handoff, in this order, **except item 7,
which runs second**: its answer can bring work into the release, so it comes early.

| # | Work | Why it is in, and why here |
|---|---|---|
| 1 | **Shipped in 0.18.1.** **Third-party licence notices** (RFC-089 §5) | Every binary shipped so far, 0.17.0 and 0.18.0, omits notices that its dependencies' MIT, BSD and Apache licences require. A `THIRD-PARTY-LICENSES` file generated from `Cargo.lock`, in the tarball and the MSIX, and CI checks it is there. First, because it is an obligation already unmet. It is release-pipeline work, so it carries the pipeline's debt with it: `test-release-tag-commit.sh` still names 0.18.0 and would fail at 0.19.0's tag commit |
| 1a | **Every Windows check by machine** (RFC-091 §3; RFC-090 §11's job, extended) | The owner's two Windows runs are withdrawn (owner, 2026-12-05). `windows-checks.yml` gains, each with a check that fails on a build without the change:<br>- the file dialog, through UI Automation (a native dialog, unlike the page);<br>- Z and Y with the Japanese keyboard layout;<br>- the remote-image placeholder, with no network request made;<br>- `lang` in each locale (what Narrator chooses its voice by);<br>- the text-size and `forced-colors` measurements item 10 needs;<br>- the four contrast themes as screenshots for the architect;<br>- the reduced run A–I.<br>First, so that item 2's dialog is checked from its first push. What a runner cannot do is reported to the architect and decided, never handed to the owner |
| 1b | **A release with no hand steps** | crates.io publishes from `release.yml` by trusted publishing (no stored token). The Store job, already written and switched off, is compared once with a manual submission, then switched on. Both follow the pushed tag, after every check; the owner's one act is the authorization in words, as before (the click was withdrawn at the owner's word, 2026-12-24: RFC-091 §8). One-time setup by the owner, done 2026-12-24: the crates.io trusted publisher, and the Partner Center credentials. Reverses the owner's 2026-11-03 deferral of Store automation: **approved by the owner, 2026-12-07**. Design: RFC-091 |
| 2 | **`rfd` 0.18** (RFC-089 §8) | Clears three unmaintained-crate warnings. It changes the file dialog every user goes through, so it lands after item 1a, which checks the dialog on Windows |
| 3 | **RFC-064 §9d, H4**: remote images wait for the reader | Previewing a document someone sent you tells them your IP address and when you opened it. It is the only way viewing reaches the network, and it has been open since 0.17.0. The design was settled on 2026-11-04: a visible placeholder with the URL, and a per-document "Load remote images" |
| 4 | **RFC-083 §5**: settings never lost silently | One bad value in the settings file resets every setting without a word, and the next ordinary action (opening a file, hiding the map) writes the defaults over the file for good. A bad value resets only itself; an unreadable file is moved aside, never overwritten, and the user is told (RFC-083 §10). Writes are already durable (RFC-068, 0.18.0). The language is remembered (RFC-073 §4.5). Storage only: the dialog is item 9 |
| 5 | **RFC-081 §3.1–§3.2**, and no dead commands | On German QWERTZ the key labelled Z performs Redo; on French AZERTY other letters move. Quick Actions lists Back, Forward, the parent command and itself, and they do nothing. One binding table declares each command's keys, and the interpreter, Quick Actions and the keyboard reference derive from it; letters match what is printed on the key; a guard requires every listed command to have a handler. **No new key is assigned here:** that waits for item 11's study |
| 6 | **RFC-078** setext H1/H2 level changes | A safe change is refused, and the documented reason is not the real one. Small and designed; moved from 0.18.0 |
| 7 | **RFC-090's recorded findings** (§9, §10) | (a) A row menu's operation that fails leaves the view focused on a node the document did not change to: the screen says something happened that did not. Built with item 6's Document Map work. (b) A read-back whose component leaves the screen before its answer leaves one script waiting in the page. The verdict is never applied, but nothing should be left behind. Large text's costs (Search at 1 MB, idle processor use) go to the large-structures release |
| ~~7~~ | **Done in 0.18.1.** **Investigation: letters lost in very fast typing** | From 0.18.0's release run: keys typed 12 ms apart lost about 1 in 20 letters in a section's text area, while every input event arrived. That is faster than any person or auto-repeat, but "nobody types that fast" is not a cause. The dev team finds the cause, and whether any input a person can produce loses text (an input-method commit, auto-repeat, paste, a slow machine), then stops and reports. **If any does, it is a file-integrity defect and is fixed in this release**, as RFC-088 was |

### Part 2 — the foundation

| # | Work | Why |
|---|---|---|
| 8 | **RFC-079** presentation foundation | No `lang` anywhere: a screen reader reads the Japanese UI in an English voice. Then `dir`, and one pass over `style.css` (69 `font-size` values in `px`, physical sides), behind a layout check that proves the default look did not move. The spike comes first, and stops the moment it would need a browser driver, Node or a new runtime dependency. The GUI harness also learns to detect a new `WebKitWebProcess` core dump directly (RFC-087 §10) |

### Part 3 — what stands on it

| # | Work | Why |
|---|---|---|
| 9 | **RFC-083** the Settings dialog | Replaces the unlabelled gear popover. With it: the Privacy group (remember recent files on or off; clear the list), and **recent files reachable while a document is open**, as "Open recent" beside Open and in Quick Actions (owner's finding, 2026-12-04). The window size is remembered (GitHub #10) |
| 10 | **RFC-080**, except §5.6 | Text size, four palettes, Windows contrast themes, and the clarity rules: the unsaved marker in words, words beside icons, no grey for information, larger targets, feedback beside the work, the user's place kept, and "zoom" used for nothing (it is still in the overview's hint and the keyboard reference). **Icons beside the words** on commands with a familiar picture (owner, 2026-12-04; RFC-080 §5.4a): the same controls and the same pass, so not a new item. Whether the WebViews follow the OS text size is measured first |
| 11 | **RFC-081**, the rest | The key study; Quick Actions as the help utility (a description per command, disabled with its reason, "Keys here"); moving between areas. RFC-087's remainder is built here: its shortcut, and "Go to Document Map" showing a hidden map. Also the overview's card focus and Space (RFC-087 §10). RFC-059 §6.3 only needs stating: 0.18.0 settled its behaviour |

**RFC-087 is not a separate item.** Its remainder is item 11's, and its layout
check over the hidden map is part of item 8's matrix. It moves to `done/` when
both land.

Eleven items: the capacity 0.18.0 named. After the revision, nine are open, plus 1a, 1b and the new 7, which are smaller.

### Stretch — RFC-074, Flathub

Linux's distribution channel since the owner withdrew AUR (2026-11-30). Today
Linux users have only a tarball. It follows item 1, because Flathub reviews
licence metadata; RFC-072's assets already exist. It is stretch, not core,
because Flathub's review is an external queue that the release must not wait
on.

**Taken as item 12, 2026-12-19** (the owner's draft manifest; RFC-074 §15).
It is built in 0.19.0 but does not hold the tag. The first Flathub version is
the first tag on which G1–G5 pass in CI.

### Moved out: large structures and the cheap editor (owner, 2026-12-04)

Planned for 0.19.0 on 2026-11-26 and 2026-11-29. Moved by the owner to its own
release after 0.19.0, with its own RFC written during 0.19.0 so that it
starts designed.

- **Today's behaviour is slow, but correct and honest.** Plain file text over
  1 MB is read-only and says why. A 10 MB section takes about 0.6 s per
  keystroke, and RFC-088 guarantees its input arrives. The map and the
  overview at 8,000 nodes are slow, not wrong. Nothing misleads and nothing is
  lost.
- **It replaces the input path that RFC-088 has just made safe.** 0.19.0
  already carries one change that touches everything, the stylesheet pass. Two
  in one release would make a regression harder to place.
- **Its design does not exist yet.** RFC-086 §5 left it to an RFC of its own.

**The exception is item 7.** If the investigation finds that a person can lose
text, and the cure is the cheap editor, the cheap editor comes in.

**Item 7's answer (2026-12-04): a person can lose text,** and the cure is not
the cheap editor. On a busy or slow machine, typing at 40–60 ms between keys
lost letters and moved the caret to the end of the field. A render writes an
older value back into the field. **RFC-090** stops that write: the page owns a
field's text while it is on screen. It is taken in under the file-integrity
exception, ahead of items 3–6. The cheap editor stays out.

**0.18.1 (owner, 2026-12-04):** RFC-090 and item 1, the licence notices, ship
first as 0.18.1. Both correct what 0.18.0 got wrong, and nothing else goes in.

### The owner's part

- **Approvals:** this scope, and each release, in words to the architect,
  who records them (item 1b; RFC-091 §8).
- **The Store listing in Japanese and English:** written by the architect.
  The owner reads it once, at the release candidate.
- **RFC-061's participants** are the owner's own arrangement. The release does
  not wait on them.

**No Windows runs by hand** (owner, 2026-12-05). The runner is Windows Server
2025, not Windows 11. What differs on Windows 11 is not checked by anyone
before release. It is named in each release's record, not given to the owner.

### The freeze, and its one exception

The freeze applies from the start, as in 0.18.0. **The exception is file
integrity**, the owner's precedent from RFC-084 and RFC-088: a defect that
loses or alters the user's text is taken in at any point.

### Out of scope, with reasons

| Deferred | Reason |
|---|---|
| Large structures and the cheap editor | Above |
| RFC-080 §5.6, the large-size layout | 0.20.0, as planned. It needs this release's text size first |
| RFC-082, right-to-left; RFC-073 §4.2, plurals | 0.20.0, as planned |
| RFC-055 and RFC-056, formats; RFC-057 and RFC-058, capability | Not a capability release |
| RFC-060 F-1 | It lives in `dioxus-swdir-tree`, on its own cadence |
| RFC-069 §2.2, the window-close guard | dioxus-desktop cannot veto a close |
| A Dioxus upgrade | Pinned at 0.7.9 until DioxusLabs/dioxus#6188 is fixed upstream: the vendored patch's removal condition |

### What this release is, named honestly

**0.19.0 is the accessibility release.** Most of it can be seen: Settings, text
size, palettes, and a Quick Actions that teaches its keys. Its riskiest part is
invisible: the stylesheet pass, which must change nothing at the default size.

## 0.20.0 — scope (owner approval, 2026-11-26 and 2026-12-09; started 2026-12-28)

M17, "Ready for every direction", as planned below, with RFC-092 and the items
carried from 0.19.0. The owner started it on 2026-12-28. The tag and the
publishing are authorized already (RFC-091 §8.17).

| # | Item | Why in this order |
|---|---|---|
| 1 | **The GUI harness checks every engine chord for its effect** (RFC-090 §23, decision 2) | First, as decided: every GUI check after it rests on its keys having worked. Small |
| 2 | **The save off the window's thread** (RFC-093) | A window that freezes for up to 2 s looks like a hang. Investigation first; then the design is written |
| 3 | **RFC-092**, drag and drop on the Document Map | The owner's request (2026-12-09). Designed. PR 1 is the core operation, with no UI |
| 4 | **RFC-080 §5.6**, the large-size layout, with **the toolbar's overflow** (RFC-081 §3.3a) and **messages beside the work** (RFC-080 §5.4.8) | One layout pass, so that each is designed against the others. The architect writes it while 1–3 are built |
| 5 | **RFC-082**, right-to-left readiness | Needs 4's layout |
| 6 | **RFC-073 §4.2**, plurals by CLDR category | Travels with 5's locales |
| 7 | Stretch: **Flathub** (RFC-074 §17–§18) | Waits for the owner's manifest. Flathub's queue never holds the tag |
| 8 | Stretch: **RFC-060 F-1** | Only if `dioxus-swdir-tree` is ready |

Every item has a Windows check on `windows-latest` (RFC-091 §3.2), and the
freeze and its file-integrity exception apply as in 0.19.0.

**Architect's own item:** the RFCs that shipped in 0.19.0 and are still in
`proposed/` (RFC-078, 079, 080, 081, 083 and 090) move to `done/`. Each
records its remainder in its Status field.

**Out, with reasons:** large structures and the cheap editor (their own
release, §"Moved out" above); RFC-055 to 058 (not a capability release);
RFC-069 §2.2 (dioxus-desktop cannot veto a close); a Dioxus upgrade (pinned at
0.7.9, as before).

## 0.19.0 and 0.20.0 — planned (owner approval, 2026-11-26)

*The plan as approved, kept as the record. For 0.19.0, the scope above
supersedes it.*

From the owner's request to serve older and visually impaired users, improve
keyboard compatibility, and prepare for right-to-left languages. Studied
against W3C, Microsoft, GNOME and Nielsen Norman Group sources; the sources
are listed in RFC-080 §9.

**0.19.0 — M16, "Readable and operable":** RFC-079 (presentation foundation
and the layout check), RFC-083 (user settings), RFC-081 (keyboard
compatibility and Quick Actions as the help utility), RFC-080 except its
large-size layout, RFC-064 H4 (already promised below), **RFC-078** (setext
H1/H2 level changes, moved from 0.18.0 on 2026-11-29), the **cheap editor for
large text** (a text area that does not send its whole value on every keystroke;
RFC-068 §12.4, RFC-088 §6), **RFC-087** (hide the
Document Map, owner's idea of 2026-11-28: the map only; the toolbar and status
bar stay), and the **large structures** design that RFC-086 §5 leaves: rows
the map's render can skip, and the overview's thousands of cards. Also **third-party licence notices** shipped with
the binaries (RFC-089 §5, owner 2026-12-02), and `rfd` 0.18 first of all (RFC-089 §8). **Recent files reachable while a document is open**, with RFC-083's privacy
group (owner, 2026-12-04). And an **investigation** found during the 0.18.0 release run:
keys typed 12 ms apart (faster than any person or auto-repeat) lost about 1 in 20
letters in a section's text area, while every input event arrived. The likely
cause is a stale render over the controlled text area; the cheap editor replaces
that text area.

**0.20.0 — M17, "Ready for every direction":** RFC-082 (RTL readiness), RFC-073
§4.2 redesigned for CLDR plural categories, RFC-080 §5.6 (large-size layout),
RFC-060 F-1 if `dioxus-swdir-tree` is ready.
**Added 2026-12-09 (owner approval):** RFC-092, drag and drop on the Document Map
(before, after or into a row; one undo step; refused drops say why before release; the editor view follows
the drop through the row menu's path; Linux and Windows checks).
**Carried from 0.19.0 (architect, 2026-12-22):**
- **The save off the window's thread** (RFC-090 §23.4, RFC-068). A save holds the window through its
  `fsync`, up to 2 s on an ordinary disk. Nothing is lost, but the window looks frozen. The draft and the
  saved text must stay one pair.
- **The toolbar's overflow** into Quick Actions at narrow widths (RFC-081 §3.3a, with §5.6).
- **Messages that wait** stand beside the work (RFC-080 §5.4.8, with §5.6).
- **The GUI harness checks every engine chord for its effect** (RFC-090 §23.2).
- **Flathub** (RFC-074 §17–§18): submitted once G5, the accessibility check inside the sandbox, holds.

Principles the owner set for this work: no look is best for everyone — follow
the system, let people adjust, keep today's look as the default; new keys are
chosen by study, never on instinct; real-user validation with older and
low-vision participants (RFC-061), which the owner is arranging.

## After 0.18.0

Only work that 0.18.0 deliberately leaves alone. Anything already in its scope
table is not repeated here.

- **Distribution:** RFC-074 (Flatpak and Flathub), after RFC-072's assets
  exist. Its G1–G5 gates and Flathub's review queue are why it does not travel
  with RFC-072.
- **Microsoft Store publishing automation**, deferred by owner decision on
  2026-11-03 after 0.17.0's `publish` job failed on credentials that were
  never configured. Azure Entra and Partner Center need more preparation than
  a release can absorb mid-flight. Until it is taken up, `release.yml` builds
  and uploads the MSIX and **skips** publishing unless the repository variable
  `STORE_PUBLISH` is `true`; submission is a manual step on the checklist.
  Worth noting for whoever picks it up: 0.17.0's MSIX is a complete, verified
  artifact, and the failure was never in the packaging.
- **Formats:** RFC-055 (TOML) and RFC-056 (the YAML feasibility spike) — M12's
  remainder, deliberately behind the polish of the format already shipped.
- **Capability:** RFC-057 (multi-document workspace and tabs) and RFC-058
  (placement-complete Document Map creation controls). A recent-files
  reachability RFC would belong here too if the owner takes it up.
- **Localization:** RFC-073 §4.2, §4.4 and §4.5 — plurals, the screen-reader
  labels and locale persistence (§4.5 now with RFC-083 in 0.19.0, §4.2 with
  RFC-082 in 0.20.0). §4.1 and §4.3 are in 0.18.0 because a raw OS
  error reaching the user is a conformance failure; the rest is a theme of its
  own.
- **Accessibility:** RFC-060's remaining findings and RFC-061. **RFC-060 §9.2
  crosses a repository boundary** — the Document Map's tree semantics are a
  feature of `dioxus-swdir-tree`, under the same ownership but on its own
  release cadence. Scheduling it inside an omriss release would hide that
  dependency rather than manage it.
- **Portability:** a web host built on RFC-075's extraction, which RFC-075 §7
  gates behind a threat-model audit RFC-064's assumptions do not survive.
- **Privacy:** RFC-064 §9d's **H4** — remote images in the preview render as a
  placeholder until the reader asks for them, rather than being fetched
  silently. 0.19.0. The one-line version of this (drop them outright) was
  rejected on 2026-11-04: it would have left a user whose own document
  contained an image staring at nothing, with no statement that anything had
  been withheld.

The RFC index is authoritative for exact titles, lifecycle state, and the next
free RFC number.
