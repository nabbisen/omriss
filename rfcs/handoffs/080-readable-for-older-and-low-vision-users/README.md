# Handoff: RFC-080 — Readable for Older and Low-Vision Users (0.19.0 item 10)

Related RFC: `../../proposed/080-readable-for-older-and-low-vision-users.md`. Read §4–§5.5 and **§11**
(the rulings and the order).

Lifecycle status: inherited from RFC-080.

**Before PR 2:** RFC-083's Settings dialog (item 9). PRs 2–4 add to it.

Files:

- `task-breakdown-pr-plan.md`: six PRs, in order.

## 0.20.0 item 4 — investigation: the layout at large sizes (RFC-080 §15; 2026-12-29)

Measure, do not design: §15 points 1–5, with the layout check, in both languages. Include screenshots for
the cells that fail. No product code changes.

Report to: `.git-exclude/review-request/080-large-layout-investigation/README.md`

## 0.20.0 item 4 — PR 1: the toolbar in one row (RFC-080 §15.1 items 1, 2, 7, 8; 2026-12-29)

The investigation is accepted (review 156). First verify that container queries with `rem` lengths work on
WebView2 and on the oldest WebKitGTK we support; stop and report if either lacks them. Then:
- the leaving order and the per-language thresholds;
- the layout-check rule (one row in every cell; thresholds at least the measured widths);
- Quick Actions' "Toolbar" group;
- Level 2, and the Windows check, red on today's build.

PR 2 (the panel), PR 3 (the region) and PR 4 (175 % and 200 %) follow, in that order.

Report to: `.git-exclude/review-request/080-pr1-toolbar/README.md`

## 0.20.0 item 4 — PR 1b: today's toolbar at 100 %, focus never lost, every language named (RFC-080 §15.2; 2026-12-29)

PR 1 is reviewed (review 157). It is not pushed: PR 1b goes on top of `651fd26`, and both are pushed after PR 1b is
accepted. §15.2 has the whole order:
1. the owner's ruling: buttons leave only above 100 % (`data-text-size` on the root, one layout-check helper,
   the rules at 100 % and above, GUI scripts restored);
2. focus moves to Quick Actions' button when the focused button leaves, or when focus would return to a
   button that has left;
3. `:lang(en)` and `Locale::ALL` in both tests;
4. the comments corrected.

Each with its mutation. The Windows item is red on today's build.

Report to: `.git-exclude/review-request/080-pr1b-toolbar/README.md`

## 0.20.0 item 4 — PR 1c: the toolbar draws its own gate (RFC-080 §15.3; 2026-12-30)

PR 1 and PR 1b are accepted and pushed (review 158). Following §15.3:
- `data-text-size` moves from the root, set by the page script, to `.toolbar`, rendered from the text-size signal;
- the rules and the focus script follow it;
- the layout check takes the attribute from the render for offered sizes;
- Level 1 is red on PR 1b, and the Linux launch check runs at 150 %.

Then PR 2 (the panel, §15.1 item 3).

Report to: `.git-exclude/review-request/080-pr1c-toolbar/README.md`

## 0.20.0 item 4 — PR 1d: the red toolbar cell on main (RFC-080 §15.4; 2026-12-30) — FIRST

PR 1c is accepted (review 159) and held locally. CI is red on `175f00f` (run `52631178186`, layout job). The
one-row rule read Quick Actions at -10.5..201 in a 540 px window (en, 200 %, 540x360, `vw` 540). §15.4 points
1–5: find the cause, judge the toolbar in its own terms if an ancestor is scrolled, start every reading at
scroll 0, remove any retry whose reason is not known, and show the layout job green three times on CI.

Then PR 2 (the panel).

Report to: `.git-exclude/review-request/080-pr1d-toolbar-cell/README.md`

## 0.20.0 item 4 — PR 1e: investigation, a page 80,540 px wide (RFC-080 §15.5; 2026-12-30)

PR 1c and PR 1d are accepted and pushed (review 160). Measure, do not fix. §15.5 points 1–5:
- the element that makes `html` 80,540 px wide;
- where it happens, and why §15's matrix read +81 in the same cell;
- whether the real app scrolls sideways at an offered size (Linux and Windows, with screenshots);
- why 319 px, only as far as 1–3 show it;
- whether `measure.js` would see a wide page at an offered size.

Then PR 2 (the panel). Its design may depend on what this finds.

Report to: `.git-exclude/review-request/080-wide-page-investigation/README.md`

## 0.20.0 item 4 — PR 1f: the check's own result never in the page (RFC-080 §15.6; 2026-12-30)

PR 1e is accepted and pushed (review 161). **First** the crash investigation
(`.git-exclude/tasks/dev-team/032-investigate-a-crash-at-launch-in-gtk.md`). Then PR 1f, §15.6 points 1–3:
1. the result goes in a `<script type="application/json">`, and the take-out code goes from every script;
2. `measure.js` judges `html`'s own width;
3. the mutations of PR 1, 1b and 1c are re-run from clean builds.

Then PR 2 (the panel).

Report to: `.git-exclude/review-request/080-pr1f-result-out-of-the-page/README.md`

## 0.20.0 item 4 — PR 2: the Document Map as a panel in a narrow window (RFC-080 §15.1 item 3, §15.7; 2026-12-30)

PR 1 is complete (review 163). **Task 033 comes first** (`.git-exclude/tasks/dev-team/033-the-gtk-key-snooper-crash-follow-up.md`),
because its harness change touches every GUI run that PR 2 makes. Then PR 2, as §15.1 item 3 says:
- narrow below 44.25 rem, measured by the page script, told to omriss; the layout check sets the class by the same rule;
- the Map starts closed, and the strip, F9 or "Go to Document Map" opens it as a panel over the Writing Area's start edge;
- the panel has its own Close. Its open state is never written to settings;
- it closes and stays open exactly as §15.1 lists, including during and after a drag (RFC-092);
- focus goes in and comes back. It is a labelled `complementary` region, not modal.

Validation (§15.1 item 7):
- Level 2: the panel state, closing rules, focus return, and the narrow rule;
- Linux GUI: open, close and focus with the real keyboard and pointer, and a drag inside the panel;
- Windows: 200 % in the default window, the Map opening from the strip as a panel, red on today's build;
- a mutation for each rule, from clean builds.

Report to: `.git-exclude/review-request/080-pr2-map-panel/README.md`

## 0.20.0 item 4 — PR 2b: the panel's first frame, every check on each window's own markup (RFC-080 §15.8; 2026-12-30)

PR 2 is accepted and pushed (review 165). Order of work:
1. RFC-092 §12.4 (the drag's Esc), first;
2. then PR 2b, which is §15.8 items 3 and 4;
3. then task 034.

After PR 2b comes PR 3 (the region beside the work, §15.1 item 4).

Report to: `.git-exclude/review-request/080-pr2b-panel/README.md`

## 0.20.0 item 4 — PR 3: messages that wait stand beside the work (RFC-080 §15.1 item 4, §15.9; 2026-12-31)

RFC-092 §12.4, PR 2b and task 034 are accepted and pushed (reviews 166–168). PR 3 follows §15.9, together with two small
items:
- RFC-092 §12.4.1, the GUI step for mouse selection in the Writing Area;
- the harness's readers ask for a character count only of objects that list `Text` (review 168).

Report to: `.git-exclude/review-request/080-pr3-region/README.md`

## 0.20.0 item 4 — PR 3b: a message is never covered; its announcement is measured (RFC-080 §15.10; 2026-12-31)

PR 3 is accepted and pushed (review 169). §15.10 has two parts:
1. **A message that waits is never covered by the panel**, and the panel's Close is never covered either. Show the
   mechanism in screenshots at the narrow cells, in both languages.
2. **Measure what each kind of message sends to assistive technology**, when it arrives and when the view changes while it
   stands (AT-SPI on Linux, UIA on Windows). Then make each message announced once, in the form the engines announce, with
   tests red on today's build where today's form is silent.

Report to: `.git-exclude/review-request/080-pr3b-region/README.md`

## 0.20.0 item 4 — PR 3c: a message spoken on Linux, from outside the page (RFC-080 §15.11; 2026-12-31)

PR 3b is accepted and pushed (review 170). Follow §15.11 points 1–4:
1. whether the shell can raise an AT-SPI announcement on its own window (ATK / at-spi2-core, the versions needed, what the runtimes ship);
2. whether a real Orca speaks it, with speech captured to a file and never to the speakers;
3. if so, build it: each message once, nothing on a view change, a GUI test red on today's build, and the docs corrected;
4. if not, report it.

Focus is never moved to a message. Then PR 4 (offering 175 % and 200 %).

Report to: `.git-exclude/review-request/080-pr3c-linux-announce/README.md`

## 0.20.0 item 4 — PR 3d: a message said when it can be heard (RFC-080 §15.12; 2026-12-31)

PR 3c is accepted and pushed (review 171). §15.12: a message that arrives while the window is not active is said once,
when the window next becomes active, if it still stands. Also:
- Level 2 for the three cases;
- a Linux GUI case with the silent Orca (another window active first), red on PR 3c;
- the failed-save case once in Japanese.

Then PR 4.

Report to: `.git-exclude/review-request/080-pr3d-said-when-heard/README.md`

## 0.20.0 item 4 — PR 3e, then PR 4's list (RFC-080 §15.13; 2026-12-31)

PR 3d's premise was false (review 172). Nothing is pushed until PR 3e is accepted.
1. **PR 3e:** revert the rule and its wiring. Keep the Japanese failed-save GUI case and the harness note. The result is PR 3c's
   behavior plus `ja`.
2. **PR 4's list (measure, do not change):** every finding in the whole matrix at every size (100–200 %), by view, window,
   language and kind, with its cause and what would remove it. Include 125 % and 150 % at 540×360.

Report to: `.git-exclude/review-request/080-pr3e-pr4-list/README.md`

## 0.20.0 item 4 — PR 4: offering 175 % and 200 % (RFC-080 §15.14; 2027-01-01)

PR 3e and the list are accepted and pushed (review 173). The bar is 0 findings in the whole matrix for every size offered.
Build §15.14 points 1–5:
1. the CSS for A–E, and F's rule for a field's value;
2. 175 % and 200 % offered;
3. Windows at every size, with the page-width gate, and a Linux GUI case at 200 % / 540 px;
4. the docs;
5. a mutation for each rule.

Report to: `.git-exclude/review-request/080-pr4-sizes/README.md`

## 0.20.0 item 4 — PR 4b: Windows red, the size names (RFC-080 §15.15; 2027-01-02)

PR 4 (`cf0f626`..`0cf0024`) is not yet accepted (review 174). Nothing is pushed.

The architect's Windows runs, on 2027-01-02:
- `53285615242`: PR 4's head;
- `53290858601`: PR 4's scripts on the build at `cafc547`;
- `53290831987`: `main` at `cafc547`.

Build §15.15 PR 4b points 1–5:
1. `mapdrop`, which is red on `main` too, and a tag blocker;
2. `colors`, which is red on PR 4 only;
3. the check's own `fit` and `textsize` faults;
4. the size names;
5. a full Windows run, green, and the red proof with a full commit id.

Report to: `.git-exclude/review-request/080-pr4b-windows/README.md`

