# RFC-089: Dependency Audit and Licence Policy

**Project:** omriss — Omriss Editor
**Milestone:** M13 — release gate (0.18.0, by the owner's decision of 2026-12-02)
**Status.** Proposed
**Document type:** Policy and implementation design
**Primary audience:** Architect, Rust developer, release engineer
**Depends on:** RFC-037, RFC-064
**Related RFCs:** RFC-072, RFC-074, RFC-088

---

## 1. Summary

omriss is to be able to say, truthfully: **"The dependencies and their
licences are checked with `cargo-audit` and `cargo-deny`."** On 2026-12-02 it
could not:
- neither tool ran anywhere, and there was no `deny.toml`;
- `cargo audit` found 14 known vulnerabilities and 13 warnings in the
  lockfile;
- `SECURITY.md` said findings "are tracked", and nothing tracked them.

This RFC sets the licence policy and the advisory policy, and makes CI
enforce both.

## 2. Licence policy (owner, 2026-12-02)

omriss stays **Apache-2.0**.

- **Allowed:** permissive licences (MIT, Apache-2.0, Apache-2.0 WITH
  LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, MIT-0, BSL-1.0,
  CC0-1.0, Unicode-3.0 and Unicode-DFS-2016), **and MPL-2.0**. MPL-2.0 is file
  scoped: it does not reach omriss's own files.
- **Never:** GPL, LGPL or AGPL, in any version.
- **Dual licences:** a crate offered under a choice of licences ("MIT OR
  LGPL-2.1") is acceptable when one allowed alternative exists, because omriss
  takes that alternative. cargo-deny evaluates SPDX expressions this way.
- **Anything else** fails CI until the architect decides it, and the owner if
  it is copyleft of any kind. A licence is added to the allow list only with
  its reason, in `deny.toml`.

**Scope.** The policy governs the Rust crates omriss is built from. It does
not govern the platform's own libraries, which omriss links at run time and
does not ship: on Linux the system WebView (WebKitGTK) and GTK are
LGPL-2.1-or-later. omriss cannot use a WebView on Linux without them, and they
are the user's system libraries, or the Flatpak runtime's. This is stated in
`SECURITY.md`'s new section so nobody reads "no LGPL" as a claim about them.

## 3. Advisory policy

- **A vulnerability** (RustSec "vulnerability") fails CI.
- **A yanked crate** fails CI.
- **"Unsound" and "unmaintained" warnings** fail CI too, unless `deny.toml`
  ignores that advisory **with its reason**: why the affected code is not
  reachable from omriss, or why no maintained replacement exists yet and what
  would replace it. An ignore without a reason is not accepted in review.
- **An advisory published after release** turns CI red on the next run. That
  is intended. The fix is an update, or an ignore with its reason, never
  silence. CI runs these checks on every push and pull request, and **once a
  week on a schedule**, so a new advisory is seen even in a quiet week.

## 4. Design

1. **Update the lockfile** to versions without known vulnerabilities,
   **keeping Dioxus at 0.7.9.** RFC-088's vendored interpreter is tied to it,
   and `check-vendored.sh` enforces that. A Dioxus bump is RFC-088's removal
   condition, not part of this work. Everything else moves as far as semver
   allows. If an advisory needs a major bump (for example `quick-xml` 0.41),
   find out which crate pulls it in, and update that crate or record the
   exception.
2. **`deny.toml`** at the root, with four sections:
   - `[licenses]`: §2's allow list, and nothing else;
   - `[advisories]`: §3, with each ignore commented;
   - `[bans]`: no wildcard versions, and duplicate versions as warnings;
   - `[sources]`: crates.io only. The vendored interpreter is a path crate and
     needs no git source.
3. **Both tools in CI**, in one `dependencies` job, run on push, on pull
   request and weekly:
   - `cargo deny check`, covering licences, advisories, bans and sources;
   - `cargo audit`, because the statement names it and it reads the same
     database independently.

   Both are pinned, as every action is (RFC-072 §12): installed at an exact
   version with `--locked`, or through an action pinned to a SHA.
4. **A policy guard:** a small check that `deny.toml`'s allow list never
   contains a GPL, LGPL or AGPL identifier, so §2's "never" cannot be undone
   by one line.
5. **`SECURITY.md`** states what is checked, how, and how often; the scope of
   §2; and that an advisory in the tree is handled by update or by a reasoned
   ignore. The statement in §1 goes where the owner chooses to publish it
   (the README).

## 5. Not in this RFC

**Third-party licence notices in the shipped binaries.** MIT, BSD and Apache
ask for their notices to accompany redistributed copies. The Linux tarball
and the MSIX carry only omriss's own `LICENSE` today. Generating a notices
file (for example with `cargo-about`) is a separate decision for the owner,
recorded here so it is not forgotten.

## 6. Validation

- `cargo audit`: 0 vulnerabilities. Every remaining warning is ignored with a
  reason in `deny.toml`, or gone.
- `cargo deny check`: passes.
- The policy guard, with a deliberate break (add `GPL-3.0` to the allow list),
  fails.
- A deliberate break of the licence check fails: a fixture crate, or an
  allow-list entry removed so that a real dependency fails.
- `check-vendored.sh` still passes, with Dioxus at 0.7.9.
- The whole test suite and CI pass, and the release dry run is run again.

## 7. Acceptance criteria

1. The §1 statement is true, and CI enforces it on every change and weekly.
2. No GPL, LGPL or AGPL crate can enter the build without CI failing.
3. Every ignored advisory carries its reason.
