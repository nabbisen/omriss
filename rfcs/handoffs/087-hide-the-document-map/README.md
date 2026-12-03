# Handoff: RFC-087 — Hide the Document Map (the 0.18.0 slice)

Related RFC: `../../proposed/087-hide-the-document-map.md`

Lifecycle status: inherited from RFC-087.

**Taken into 0.18.0 by the owner on 2026-12-03, before the owner's Windows
checks.** Build RFC-087 §6. Its commit becomes the release candidate. Then
the architect pushes it, checks CI, and rebuilds the Windows exe.

**State:** PR 1 landed; its report is waiting for review.

The report goes to `.git-exclude/review-request/087-hide-map/README.md`.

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
