# RFC-089: Dependency Audit and Licence Policy

**Project:** omriss — Omriss Editor
**Milestone:** M13 — release gate (0.18.0, by the owner's decision of 2026-12-02)
**Status.** Implemented (0.18.0) — `deny.toml`, the Dependencies workflow (push, PR, weekly), the policy guard. Third-party notices (§5) and `rfd` 0.18 (§8) are 0.19.0, designed in §9.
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
file (for example with `cargo-about`) is a separate decision for the owner.
**Owner, 2026-12-02: 0.19.0.** A `THIRD-PARTY-LICENSES` file is generated from
`Cargo.lock` and shipped in the Linux tarball and the MSIX, and CI checks that
it is there.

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

## 8. Decisions on the implementation (2026-12-02)

Accepted.
- `cargo audit` went from 14 vulnerabilities and 13 warnings to 0
  vulnerabilities and 8 warnings, each ignored with its reason.
- `cargo deny check` passes, and so does the policy guard with its self-test.
- Every §6 break fails as it should.
- Dioxus stays at 0.7.9, and `check-vendored.sh` passes.

- **`libfuzzer-sys`'s NCSA: the per-crate exception stays.** NCSA is
  permissive, but the crate is built only under `cfg(fuzzing)` and is in no
  build of omriss. An exception for one crate admits nothing else. Adding
  NCSA to the list would admit it everywhere, unasked.
- **`rfd` 0.15 → 0.18 is not taken into 0.18.0.** It would clear the three
  unmaintained zbus warnings. But it is outside semver and changes the file
  dialog on every platform after the release candidate has been checked. It is
  **the first change after 0.18.0**, with the reduced run's Open-dialog check.
- **A separate `dependencies.yml` workflow** is accepted, so the weekly run
  does not repeat the Windows tests.
- **`scripts/audit.sh` reads its ignores from `deny.toml`**, so the two tools
  share one list of reasons. Accepted.
- **Found while doing this: check J could not have passed.** It typed into a
  1 MB plain file text, which is read-only above 1 MB since RFC-068 PR 4. The
  check now types at 0.9 MB in plain file text, which is still above the
  624 KB loss threshold, and checks the read-only notice at 1 MB and 5 MB.
  The owner's run of check J would otherwise have failed on the checklist's
  own command.

Not done, by design: the README statement (§1; the owner places it) and
third-party notices (§5; the owner's decision).

## 9. 0.19.0: notices and `rfd` 0.18 — design (2026-12-04)

Items 1 and 2 of 0.19.0's scope (ROADMAP). Both are follow-ups of this RFC,
so they are designed here rather than in a new one.

### 9.1 Third-party notices

1. **One file, `THIRD-PARTY-LICENSES.md`, committed at the repository root.**
   It is generated from `Cargo.lock` by `cargo-about` (MIT OR Apache-2.0; the
   same publisher as `cargo-deny`), pinned to one version in CI.
   **Committed, not generated at packaging time:**
   - every channel ships the same reviewed file: the tarball, the MSIX, and
     Flathub later, whose builds are offline;
   - a dependency change shows its licence change in the same diff.
2. **CI keeps it true.** The lint job regenerates the file and fails if it
   differs, saying the one command that fixes it. A lockfile change without a
   regenerated file cannot merge.
3. **What it covers:** every crate in a build of omriss on Linux, Windows and
   macOS, including the vendored `dioxus-interpreter-js`. It excludes crates
   that are only used to build or test (`dev-dependencies`, `cfg(fuzzing)`).
   Each licence's full text appears once, with the crates under it. A crate
   that cargo-about cannot classify fails the generation; it is never
   skipped.
4. **One licence list.** cargo-about's accepted list must equal
   `deny.toml`'s allow list. `check-deny-policy.sh` checks the two agree, so
   the policy is still written in one place.
5. **Shipped beside omriss's own licence:**
   - the tarball gets `THIRD-PARTY-LICENSES.md` next to `LICENSE`;
   - **the MSIX gets both.** Today it carries neither: it has only the
     executable, the manifest and the assets.

   `release-facts.sh` (or the packaging step) fails a package that lacks
   either file.
6. **Not built:** a licences screen inside the app. Shipping the file is
   what the licences ask for. A screen would be a UI decision for RFC-083 or
   RFC-081, if a finding asks for one.
7. **The pipeline's debt travels with this PR.**
   `scripts/test-release-tag-commit.sh` hard-codes 0.18.0, so it would fail at
   0.19.0's tag commit. It is rewritten to derive its versions from the files
   (the workspace version, and the newest dated CHANGELOG heading), and it is
   proven by running it against a copy in each state: before a tag commit and
   after one.

### 9.2 `rfd` 0.18

1. **The update:** `rfd` 0.15 → 0.18, keeping the default features
   (`xdg-portal` and `wayland` on Linux). The three zbus ignores leave
   `deny.toml`, and the audit stays at zero.
2. **The minimum Rust version splits, and both are checked.**
   - `rfd` 0.18 needs Rust 1.92. Only the unpublished `omriss` app depends on
     it, so **the app crate declares 1.92**.
   - The published `omriss-core` and `omriss-ui` keep 1.88.

   Today no job checks 1.88, so the claim is unverified. A CI job builds the
   two published crates with the declared toolchain, so the number on
   crates.io is a tested fact. If 1.88 already fails, the report gives the
   lowest version that passes, and the architect decides.
3. **A dialog that cannot open must not look like Cancel.** On Linux, with
   no portal and no fallback, the dialog returns "no file", exactly as Cancel
   does (`known-limitations.md`: "May silently return no file"). PR 2
   measures what 0.18 does:
   - with the portal;
   - without the portal (is there a zenity fallback?);
   - with neither.

   **If "could not open" can be told apart from "cancelled",** omriss says so
   in words, in both locales, and the limitation entry goes. **If it cannot,**
   the dev team stops and reports, with the options; the architect decides.
4. **The Windows filter rule still holds:** the first extension of the first
   filter remains Save As's default. `filter_tests.rs` keeps guarding it.

### 9.3 Decisions on PR 1 (2026-12-04)

Accepted:
- 442 crates built, 446 listed. The four extra are named, and any other
  extra fails.
- 28 standard texts were replaced by the crates' own files, Microsoft's
  copyright line among them.
- Line endings are pinned.
- Every mutation is caught.

1. **The WebView2 loader: kept** (`7bb8c94`). The rule §9.1.3 meant is
   **"what is in the binary is covered, whatever carries it"**: code a crate
   brings under other terms is covered too. Releases up to 0.18.0 lacked
   this notice; the next release corrects it.
2. **The Rust standard library is in the binary too**, by the same rule. It
   gets its own section with Rust's licence texts (MIT and Apache-2.0), and
   the script fails if the section is missing. The source of the text (the
   installed toolchain's files, or a committed copy pinned by hash) is the
   dev team's choice, recorded in the report.
3. **No placeholder copyright line.** The block for crates that ship no
   licence file does not print `Copyright (c) <year> <copyright holders>`.
   Instead it says, in one sentence, that these crates publish no copyright
   line and their authors are named above, then gives the licence's
   permission text. Nothing is invented and nothing reads as unfinished.
   Options 2 and 3 of the report are not taken.
4. **"Each licence's full text appears once" means each distinct text once.**
   Copyright lines are kept, so there are several MIT blocks. Accepted.
5. **cargo-about in CI:** compiling it on every lint run is accepted for now.
   A pinned release binary verified by SHA-256 is a later improvement, not a
   requirement.
6. `dioxus-swdir-tree` and `-core` publishing no licence file is the
   owner's. It is recorded in the review, not in this release's gate.

### 9.4 Decisions on PR 1b (2026-12-05)

**Accepted and pushed** (`540b060`):
- Rust's MIT and Apache texts are a committed copy pinned by SHA-256. The
  toolchain's SPDX templates carry the very placeholder this forbids.
- The sentence is reworded truthfully: eleven crates name no author.
- The Apache appendix's `[yyyy]` is left alone, because it is licence text.

**The standard library's own dependencies** (gimli, addr2line,
rustc-demangle, compiler_builtins, Unicode data, and others) are in the
binary, so §9.3.1's rule covers them.

**Decision: ship the toolchain's `COPYRIGHT-library.html` beside the notices**,
taken from the toolchain that built the release:
- `$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html`;
- it is part of the `rustc` component, so the minimal profile has it;
- it is exact for the binary it ships with, and needs no upkeep.

`THIRD-PARTY-LICENSES.md`'s standard-library section names the file.
`release-facts.sh package` fails a tarball or MSIX staging folder without
it. Rust's own two texts stay in the notices.

### 9.5 Decisions on PR 1c (2026-12-05)

**Accepted and pushed** (`6d18d60`): the toolchain's file is shipped and
checked to be that toolchain's. The notices call it Rust's list, never a
complete one.

**The gap: `addr2line` and `object`** are linked into the Linux build and
named nowhere. **0.18.1 does not ship with a known gap** in the very notices
it adds.
1. **Option 1:** the standard-library section names `addr2line` and `object`
   with their licence and copyright lines, pinned like Rust's two texts. The
   same goes for `compiler-builtins`' `libm`, if the check below finds it
   uncovered.
2. **A guard instead of a promise to recheck.** CI gets the `rust-src`
   component and compares the standard library's `library/Cargo.lock` with
   what `COPYRIGHT-library.html` and our standard-library section cover. A
   crate covered by neither fails, naming itself. Then a new toolchain
   cannot open a gap silently. A crate covered by our own graph at another
   version (`miniz_oxide`) counts as covered when its licence text is the
   same.
3. **Option 3, reporting the gap to `rust-lang/rust`,** is outward-facing.
   It is offered to the owner, not done by default.

### 9.6 Decisions on PR 1d (2026-12-05)

**Accepted and pushed** (`e5f74e0`).
- `addr2line`, `object`, `compiler_builtins` and `libm` are quoted from
  `rust-src` and pinned.
- `scripts/check-std-notices.sh` runs in the lint job and checks the
  standard library's lock file and its in-tree licence files.
- 7 of 7 mutants are caught.

1. **`compiler_builtins` named, beyond §9.5:** accepted. Erring towards more
   is the rule's direction.
2. **The guard reads licence files as well as the lock file:** accepted.
   Without that, `libm` is invisible.
3. **The guard must also run where the release is built.** A `stable` update
   between the last CI run and the tag build would otherwise ship a toolchain
   no guard has seen. `release.yml`'s `verify` job runs
   `check-std-notices.sh` and records `rustc --version`. Each build job
   fails if its own `rustc --version` differs. The checklist line becomes
   unnecessary and goes.
4. **One list for every target:** accepted. The Windows package carries a
   little more than it needs, which errs towards more.

### 9.7 PR 1e accepted (2026-12-05)

Pushed (`e034b68`).
- `verify` runs the standard-library guard and its self-test, and publishes
  `rustc --version`. The `linux` and `package` jobs refuse a different
  `rustc` before testing.
- 13 of 13 mutants are caught.
- The choices are accepted: the self-test also runs in `verify`, and a
  mismatch tells the user to re-run the whole workflow.
- `release` and `publish` build nothing, so they do not compare.

### 9.8 PR 2 accepted; a dialog that never opened is said (2026-12-07)

**Accepted and pushed** (`8434f12`):
- `rfd` 0.18; the three `zbus` ignores and 386 lines of notices are gone;
- `crates/app` declares Rust 1.92, while `omriss-core` and `omriss-ui` keep
  1.88, built in CI by `check-msrv.sh` (new job `msrv`);
- the Windows checks pass on the 0.18 build (`47743835848`), including a
  Save As name without an extension.

**The question PR 2 stopped at:** with `rfd` 0.18, "cancelled" and "could not
open" are both `None`. Today, on a Linux with no portal and no `zenity`, Open
and Save As do nothing at all. The user is not told why, and with Save As,
not told that nothing was saved. That misleads.

**Decision: a "no file" that comes back faster than any person could cancel
means the dialog never opened, and omriss says so.**
- Measured: the failure returns in 0.5 to 7 ms. A person needs a window
  drawn, seen and dismissed, which takes hundreds of milliseconds.
- **The limit is 300 ms**, from the call to its answer. Faster than that,
  "no file" is reported as "the dialog did not open". Slower, it is a cancel,
  as today.
- **When it speaks, it is right.** A portal that answers at once, with no
  window, has also not opened one. A failure slower than 300 ms, such as a
  portal that times out first, still looks like a cancel. That is today's
  behaviour, so nothing is made worse, and it stays in
  `known-limitations.md`, narrowed to that case.
- **The message**, in the status line, in both locales, plain and never
  blaming. It says what happened and what to do:
  - Open: the file dialog could not open, so no file was opened.
  - Save As: the file dialog could not open, so **nothing was saved**. Your
    text is still here.
  - On Linux, both add: omriss needs the desktop's file-chooser portal or
    `zenity`. A file can also be opened by passing its path to `omriss`.
- Every caller of the dialog goes through one function that times it. No
  caller keeps its own copy of the rule.

Handoff: `rfcs/handoffs/089-dependency-audit-and-licence-policy/` (PR 2b).

**RFC-091 PR 3** (`9a6a0ac`, a dry run of a released tag) is accepted as
built. Its CI proof waits for the first tag cut after it, 0.19.0: a dry run
runs the tag's own scripts, which is what a real run does, and the rehearsal
must stay faithful to it. Mixing `main`'s script with the tag's tree
(option 2) was rejected for that reason. Until 0.19.0, `[Unreleased]` has
notes, so a dry run from `main` works.

### 9.9 PR 2b accepted; serde_json 1.0.157 (2026-12-07)

**PR 2b accepted** (`dd6e5f7`, review fixes `6d1866e`): one function,
`ask_dialog`, asks every `rfd` dialog and times it. "No file" in under 300 ms
is said in the status line, in both locales, as §9.8 decided. A source test
fails if any other code asks a dialog. On Linux it was shown with no portal
and no `zenity` (Open and Save As, en and ja); with the portal, Escape still
says nothing. On Windows the dialog cannot be made to fail on the runner, so
the Windows checks prove the other half: a real Cancel shows no error.
The Japanese wording was read by the architect and kept.

**serde_json 1.0.157.** Two advisories published on 2026-12-06
(RUSTSEC-2026-0649, RUSTSEC-2026-0650) made `scripts/audit.sh` fail on
`main`. Updated rather than ignored: it is a patch release, the published
crates still build with Rust 1.88, and the notices were regenerated.
omriss's own JSON reading does not use `serde_json`; Dioxus uses it for the
messages between the page and the program.

## 10. RUSTSEC-2026-0717: tao 0.34.8, ignored because nothing reaches it (2026-12-23)

The advisory was published on 2026-12-23. The Dependencies workflow turned red on `fafd078` with no change of
ours.

**The finding:** on X11, `tao`'s functions that return a raw display handle call `XOpenDisplay` without
checking for null. That is undefined behavior, and in practice a crash, when no display can be opened.

**Where it stands:**
- It is fixed in `tao` 0.37.2.
- **`dioxus-desktop` 0.7.10, the newest 0.7, still requires `tao ^0.34`.** Only the 0.8 alphas move on.
- omriss cannot update within semver, and does not take an alpha for a release.

**Nothing in omriss reaches it.** The architect read, on 2026-12-23:
- omriss's sources: no `set_parent`, `raw_display_handle`, `display_handle` or `HasDisplayHandle`;
- `dioxus-desktop` 0.7.9: the web view is built with `build_gtk`, the menu with GTK, and the file dialogs
  without a parent;
- every locked crate that asks for a display handle: only `rfd` does, in `set_parent`, which nothing
  calls.

**Decided:** the advisory is ignored in `deny.toml`, with that reason. It goes with `dioxus-desktop` 0.8.

**The reason must stay true by construction, not by a reading that ages.** The dev team adds a guard. It
fails when omriss's sources call `set_parent` on an `rfd` dialog, or ask any window or event loop for a
display or window handle. It goes with a self-test that shows each pattern caught, and runs in CI's lint
job. When it lands, the reason in `deny.toml` names it.

**Not in the advisory, and recorded:** `tao`'s X11 device-event thread (`platform_impl/linux/device.rs`) also
calls `XOpenDisplay` without a check. It runs only on X11, where GTK has already opened the display. It is
the same class of fault, it goes with the same update, and it is not newly introduced.

### 10.1 The guard accepted; one more reach (2026-12-23)

**Accepted:** `9fc44ab`.
- `scripts/check-display-handle.sh` runs in CI's lint job, with a self-test of 21 cases.
- Each of its nine patterns is caught when removed.
- It passes on today's tree.

**Not yet covered: a `Cargo.lock` change.** The ignore's reason also rests on `dioxus-desktop` 0.7.9 never
asking `tao` for a handle. That crate holds the `tao` window, and a bump to 0.7.10 or later would change it
unseen.

So the guard also reads, with the same patterns as calls, the locked source of **every crate that depends
on `tao` directly**. Today that is `dioxus-desktop`. It finds them through `cargo metadata --locked`, never
by a list typed by hand.
- If that source cannot be found (an offline machine with no registry), the guard fails, with that reason.
- Red proof: the guard pointed at a copy of the locked `dioxus-desktop` with one call added.
- It goes with the ignore, when `dioxus-desktop` 0.8 lands.

### 10.2 §10.1 accepted (2026-12-24)

**Accepted:** `235fe8a`.
- The guard reads the locked source of every direct dependent of `tao`, found by `cargo metadata --locked`.
  Today that is `dioxus-desktop` 0.7.9, and it passes.
- It fails, and says why, when it cannot read the source.
- Red proof: the real locked `dioxus-desktop`, copied with one `set_parent` added, fails.
- Two single-layer mutants survive as equivalent, and the report says so. Both layers removed together are
  caught.

**The ignore's reason now stays true by construction, as far as the lock reaches.**

## 11. Rust 1.101.0: three crates move into Rust's list; the self-test's subject goes stale (2026-12-24)

CI `51603740969` on `0be4a31`, lint, "Standard library notices", red:
`FAIL  miniz_oxide's licence text differs (the check passed)`. The runner's
`stable` moved from 1.100.1 to **1.101.0** (2026-12-22) between that run and
the green one before it (`51594283452`).

Reproduced here with 1.101.0's `rust-src`:
- **The check itself passes.** Every package is covered. What changed is
  who covers what: 1.101.0's `COPYRIGHT-library.html` now names
  `adler2 2.0.1`, `memchr 2.8.3` and `miniz_oxide 0.9.1`. Under 1.100.1
  "from our texts" was addr2line, adler2, memchr, miniz_oxide, object;
  under 1.101.0 it is addr2line, object.
- **The self-test is wrong, not the notices.** Its case "miniz_oxide's
  licence text differs" changes our copy of miniz_oxide's text and expects
  the check to fail. Now Rust's list names that crate, so our text is no
  longer what covers it, and the check rightly passes. The subject was
  hard-coded on a fact that a toolchain can change.

Decision:
- The case picks its subject from the toolchain it runs on: a crate that
  the library's lock file has, that Rust's list does **not** name, and
  whose text ours shows. If there is none, the self-test fails and says
  so, because a case that has nothing to test must not pass.
- The same for every other case with a hard-coded crate whose premise is
  "covered by our text" or "named by Rust's list". Each case states its
  premise, and checks it before it mutates anything.
- Our three now-redundant texts (adler2, memchr, miniz_oxide) stay: more
  notices than needed is never wrong, and a build with 1.100.x still needs
  them. `THIRD-PARTY-LICENSES.md` is generated, not edited by hand.
- Proof: green on 1.101.0 and on 1.100.1 (both installed with `rust-src`);
  each rewritten case red when its premise check is removed.

This holds the 0.19.0 tag: `verify` runs the same self-test on `stable`.
Order to the dev team: PR 3 of this RFC's handoff.

### 11.1 PR 3 accepted (2026-12-26)

`03b2411`. Each case's subject comes from the toolchain it runs on (roles
*covered*, *listed*, *own*). A role with no subject fails the self-test with
its premise named. The log prints the subjects. Re-run here: the self-test
and the check are green on 1.101.0 and 1.100.1, with the same subjects on
both (`addr2line 0.27.1`, `cc 1.4.3`, `compiler-builtins/LICENSE.txt`).
The check's "from our texts" is as §11 says. CI `51866337066` on
`3e75504`: green.

Accepted as the dev team left it: `subjects()` repeats the check's parsing,
and the self-test's premise cases are what notice if the two drift.
