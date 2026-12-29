# Handoff: RFC-093 — The Save Off the Window's Thread

Related RFC: `../../proposed/093-the-save-off-the-windows-thread.md`

Lifecycle status: inherited from RFC-093.

0.20.0 item 2.

## Investigation (2026-12-28)

Report on RFC-093 §3, points 1–5, from the code and with the measurement. Do not change product code. Do
not design: list the options with their facts, and the architect decides.

Report to: `.git-exclude/review-request/093-save-investigation/README.md`

## PR 1 — the document save off the window's thread (RFC-093 §4.1–§4.5, §4.7; 2026-12-29)

Investigation accepted (review 146). Build §4.1–§4.5 with §4.7's checks. Verify §4.5 (the close handler
blocks before the process ends, on Linux and Windows) first, and stop if it does not. The Linux and the
Windows checks must each be red on today's build. PR 2 (the settings writer, §4.6) comes after.

Report to: `.git-exclude/review-request/093-pr1-save-off-thread/README.md`

## PR 1b and PR 2 (RFC-093 §5, §4.6; 2026-12-29)

PR 1 accepted (review 148).
- **1b:** Save As replaces a waiting Save, and a Save behind a waiting Save As adds nothing (tests, and a
  mutation for each). `windows-save-gap.yml` also runs on pushes to `main` that touch the save path, its
  scripts or itself.
- **PR 2:** the settings writer of §4.6, designed against PR 1's code, with the Linux check (a hidden Map
  on the slow-save build no longer holds the window) and the Windows check (`savegap`'s Map-hiding click
  becomes a second case). Each must be red on the build before.

Report to: `.git-exclude/review-request/093-pr1b-pr2/README.md`
