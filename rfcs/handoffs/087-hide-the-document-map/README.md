# Handoff: RFC-087 — Hide the Document Map (the 0.18.0 slice)

Related RFC: `../../proposed/087-hide-the-document-map.md`

Lifecycle status: inherited from RFC-087.

**Taken into 0.18.0 by the owner on 2026-12-03, before the owner's Windows
checks.** Build RFC-087 §6. Its commit becomes the release candidate. Then
the architect pushes it, checks CI, and rebuilds the Windows exe.

**State:** PR 1–2 landed; PR 3's report is waiting for review.

The report goes to `.git-exclude/review-request/087-hide-map-4/README.md`.

## PR 1 — RFC-087 §6

Build items 1–7 of §6.

Constraints:
- `omriss-core` is unchanged;
- no new shortcut;
- both locales, through the catalog;
- the button is a word, never an icon alone, and never hidden itself;
- no new dependency.

Tests:
- level 2: the toggle hides and shows the map in every view; the button's
  label in both locales; the map is absent from the tree when hidden; RFC-060's
  landmark test in both states; focus leaves a hidden map for the Writing
  Area;
- settings: an old settings file loads with the map shown; the choice
  survives a save and load;
- the Quick Actions command toggles, and the keyboard reference lists it.

GUI, once, `en_US`, with a screenshot of each state:
- hide;
- write and save;
- use search and the breadcrumb while hidden;
- show the map again with the button and with Quick Actions;
- restart, and confirm the choice is remembered.

Also:
- **`owner-windows.md`** gains one row for this: hide, show, restart,
  remembered. Keep the file short.
- **Docs:** `working-in-layers.md` (or wherever the Document Map is
  explained), the keyboard reference, and the CHANGELOG `Added`.

Gates: fmt, clippy `-D warnings --locked`,
`cargo test --workspace --locked --no-fail-fast` with both counts,
`check-rfcs`, `mdbook build docs`, `check-workflows`, `check-vendored`,
`check-deny-policy`, the wasm32 build, Windows clippy, and the Linux
`reduced-run.sh` and check J again, since the toolbar changed.

## PR 2 — RFC-087 §7

While the map is hidden, the plain file text view shows the map's sentence
about why there is no structure. Use the same function and key; it is never
shown twice.

Tests:
- level 2: every "why" case, in both locales, hidden and shown;
- a mutation that shows it twice is caught.

GUI: one screenshot of a broken `.json` with the map hidden.

## PR 3 — RFC-087 §8

1. **The side-nav toggle** (§8.1–§8.5): "« Hide" in the map header; when
   hidden, the full-height strip ("»" over "Map") at the left edge, one
   button; the toolbar button removed; neither on Welcome; focus as §8.5.
2. **Aligned labels** (§8, finding 2): a fixed-width caret slot on every row;
   a leaf's slot empty, not clickable, `aria-hidden`.

Tests:
- level 2 for both states, both locales: names, placement, the strip as one
  button, absent on Welcome, focus as §8.5; RFC-060's landmark test;
- the caret slot is the same width on branch and leaf rows, by a CSS rule
  test or a computed-style check in the GUI;
- mutations.

GUI screenshots:
- shown;
- hidden with the strip;
- the map with a mix of branch and leaf siblings, aligned;
- Japanese, at 640px.

Also:
- `owner-windows.md` row M says "« Hide" and "» Map";
- docs and the CHANGELOG follow;
- `map-toggle.sh`, `reduced-run.sh` and check J are run again.

## PR 4 — RFC-087 §9.4

- The overview's Enter and arrow keys act only when focus is the overview's
  own (a card, or the application root).
- Remove PR 3's two local guards.

Tests:
- Enter on every toolbar button, and on « Hide and the strip, in the
  overview: no card opens, and the button does its own job;
- Enter on a card still opens it;
- a mutation that removes the check is caught.

GUI: the same, once. Then `reduced-run.sh` and check J again. This commit is
the release candidate.
