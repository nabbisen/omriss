# RFC-083 — Task Breakdown and PR Plan

Related RFC: `../../proposed/083-user-settings.md`

Lifecycle status: inherited from RFC-083.

## PR 1 — storage that never loses settings (§10)

Constraints:
- RFC-036's invariant: settings never contain document content.
- Writes stay on `write_durably`.
- No visible change except the notice (§10.6) and the remembered language.

Work:
- The loader with three outcomes, value-by-value reading, unknown keys kept
  (§10.1–§10.3).
- Move-aside of an unreadable file, and the session that writes nothing when
  the file cannot be read or moved (§10.4).
- One in-memory copy and one writer (§10.5). List every current call of
  `AppSettings::load` and `save` by construction, and say where each one
  went. Add a source test that forbids `load` outside start-up.
- The notice (§10.6), both locales.
- The language (§10.7): stored when chosen, absent means follow the computer.

Tests (level 1–2):
- Round trip.
- One wrong value: every other value is kept, and the outcome names the
  reset value.
- Unknown keys survive a load and a save, byte-for-byte in value.
- Not TOML: `.bak` holds the old bytes exactly, and the new file is written
  only after it.
- An unreadable file (mode 000 on Linux): nothing is written this session,
  and the notice says so.
- **The regression that motivates this:** with a damaged file, open a
  document, then hide the map. The damaged bytes are still in `.bak`, and
  no setting was silently reset without the notice.
- Language: absent → detected; chosen → restored at restart; unknown tag →
  reset with the notice.
- A GUI run: damage the file, start, see the notice, dismiss it, restart
  clean.

Mutations: list each one and show that it is caught. At least:
- `load` called from `actions.rs` again;
- the move-aside skipped;
- unknown keys dropped.

Docs:
- `docs/` (where settings are described) and `SECURITY.md` (the file holds
  recent paths in plain text, as the owner asked);
- CHANGELOG.

Gates: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace
--locked` with its counts, `check-rfcs`, `mdbook build docs`,
`check-workflows.sh`, the wasm32 build, and Windows clippy `-D warnings`.

## Round 2 (2026-12-08)

Do RFC-083 §11 items 1–7. Item 1 (two processes) and item 2 (values kept) come first.
Use the shared source-reading helper from RFC-064 §9f.6.
Report: `.git-exclude/review-request/083-settings-storage-2/README.md`.

## Round 3 (2026-12-08)

Do RFC-083 §12 items 1–6. Item 1 comes first.
Report: `.git-exclude/review-request/083-settings-storage-3/README.md`.

## Round 4 (2026-12-08; before the 0.19.0 tag)

Do RFC-083 §13 items 1–7.
Report: `.git-exclude/review-request/083-settings-storage-4/README.md`.

## PR 2 — the Settings dialog (RFC-083 §15; 0.19.0 item 9)

Do §15 items 1, 2, 4, 5, 8 and 9: the dialog, Language, Line wrapping (made real), Privacy, the
disclosures, Reset, and storage.
Report: `.git-exclude/review-request/083-dialog/README.md`.

## PR 3 — Open recent and the window size (RFC-083 §15 items 6, 7)

After PR 2 (it uses the Privacy setting).
Report: `.git-exclude/review-request/083-open-recent/README.md`.

Gates for each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace --locked` with its
counts, a CRLF clone, `check-rfcs`, `mdbook build docs`, the wasm32 build, Windows clippy, the dependency
and notices checks, `scripts/check-layout.sh`, and the Windows checks on a wip branch, with red proofs.

## Item 9, round 2 (2026-12-20; before the 0.19.0 tag)

Do RFC-083 §16 items 1–7.
Report: `.git-exclude/review-request/083-round-2/README.md`.
