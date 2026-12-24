# Handoff: RFC-089 — Third-Party Notices and `rfd` 0.18 (0.19.0 items 1–2)

Related RFC: `../../done/089-dependency-audit-and-licence-policy.md` (§9 is the design)

Lifecycle status: inherited from RFC-089.

0.19.0's first two items (ROADMAP, "0.19.0 — scope"). **PR 1 accepted and pushed (2026-12-04).** PR 1 first: every
binary shipped so far lacks notices its dependencies' licences require.

Reports:
- PR 1: `.git-exclude/review-request/089-notices/README.md`
- PR 1b (decisions on PR 1, RFC §9.3): `.git-exclude/review-request/089-notices-2/README.md` (accepted)
- PR 1c (RFC §9.4): `.git-exclude/review-request/089-notices-3/README.md`
- PR 2: `.git-exclude/review-request/089-rfd-018/README.md` (accepted)
- **PR 2b** (RFC §9.8): `.git-exclude/review-request/089-dialog-did-not-open/README.md`

Files:

- `task-breakdown-pr-plan.md` — two PRs, constraints, gates and proofs

## PR 3 — the self-test follows the toolchain (RFC §11, 2026-12-24)

Rust 1.101.0 moved adler2, memchr and miniz_oxide into Rust's own list; the
self-test's hard-coded subject went stale (CI `51603740969`). The order is
RFC §11. It holds the 0.19.0 tag.

Report to: `.git-exclude/review-request/089-std-notices-1101/README.md`
