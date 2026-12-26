# Handoff: RFC-074 — Flatpak packaging and Flathub publishing (0.19.0 item 12)

Related RFC: `../../proposed/074-flatpak-packaging-and-flathub-publishing.md`. Read it whole: §5
(manifest), §7 (G1–G5), §8 (behaviour under the sandbox), §10 (CI), and **§15** (the owner's draft, the
corrections, the rulings and the order).

Lifecycle status: inherited from RFC-074.

**The starting point** is the owner's draft:
`.git-exclude/tasks/owner/flathub-draft/io.github.nabbisen.omriss.yml`. Apply §15.1's corrections. Do not
edit the owner's file; the manifest's home is `packaging/flatpak/`.

**It does not hold the 0.19.0 tag** (§15.2).

## Three PRs, in order (§15.4)

Each one's report is `.git-exclude/review-request/074-prN/README.md` (N = 1 … 3).

### PR 1 — the manifest and its CI job

- `packaging/flatpak/io.github.nabbisen.omriss.yaml`, every permission with its reason.
- G4: the GNOME runtime version that provides `webkit2gtk-4.1`, and whether its SDK has `libxdo`, with
  the command output. If `libxdo` is absent, build it as a module from a pinned source with its checksum.
- The CI job `flatpak`: build, `flatpak-builder-lint` (manifest and MetaInfo), `desktop-file-validate`.
  Every action pinned to a commit. It runs on `packaging/**`, `Cargo.lock`, tags, and by hand. Show it
  failing on a broken manifest (red proof).
- `flatpak` and `flatpak-builder` exist on this machine. Install runtimes with `--user`; **never sudo**.

### PR 2 — the gates inside the sandbox, and §8

- G1, G2, G3 and G5 run by machine in CI, inside the sandbox, with the document portal running. G2 is
  the save path against a portal path, with byte equality and undo. G5 is AT-SPI.
- §8.1, §8.2 and §8.3 (with §15.3's words for remote images) built, with level-2 tests, in both
  languages. `PRIVACY.md` says which channel does what.

### PR 3 — the release side

- `cargo-sources.json` generated from the tag's `Cargo.lock` by the release workflow.
- Screenshots by `scripts/gui/` (§15.3), under `packaging/linux/screenshots/`, linked at the tag.
- The MetaInfo's release entry.
- The submission package in `.git-exclude/release/<version>/flathub/`, so that the owner's part is one
  action or none.

## Gates for each PR

fmt, clippy `-D warnings` with `--locked`, `cargo test --workspace --locked` with its counts, a CRLF clone,
`check-rfcs`, `check-workflows`, the dependency and notices checks, and the `flatpak` job green. Nothing is
given to the owner to test.

## PR 1 accepted; then PR 2 and PR 3 (2026-12-20; does not hold the tag)

Do RFC-074 §16 (the Exec line, the hashed generator, the metadata check, §8.1's words), then PR 2 and PR 3 as above.
Report: `.git-exclude/review-request/074-pr2/README.md`.

## PR 2b and PR 3 (2026-12-20; do not hold the tag; G5 holds the submission)

Do RFC-074 §17: PR 2b (G5's cause, with the control first) and PR 3 (as decided there), and the Japanese words.
Report: `.git-exclude/review-request/074-pr2b and 074-pr3/README.md`.

## PR 2b first, then PR 3 (2026-12-21; do not hold the tag)

Do RFC-074 §18: PR 2b (G5, with the control first), then PR 3.
Report: `.git-exclude/review-request/074-pr2b/README.md`.

## Flathub's AI policy; the owner's decision (2026-12-23; does not hold the tag)

Read RFC-074 §19 and §20 first. **Never write or edit a Flathub manifest for submission, `flathub.json`, or
any text of the Flathub submission.** The current manifest may change in PR 2b only to test a cause.
Then follow §20.2: PR 2b, then (after the owner's manifest) PR 3.
Report: `.git-exclude/review-request/074-pr2b/README.md`.

## PR 2c: G5's fix (2026-12-23; does not hold the tag)

Do RFC-074 §21.2. Each item below is proven as stated.

1. **The code** (§21.2.2):
   - `gio::Application`, `NON_UNIQUE`, set as the default, alive for the whole process;
   - Linux-only;
   - `gio` at the locked 0.18 version, with **no new crate in `Cargo.lock`**;
   - the ID in one constant, with a test that it equals the MetaInfo's `<id>` and the desktop file's name.
2. **The current manifest gets `--env=WEBKIT_FORCE_SANDBOX=1`**, with its reason in a comment.
   - `check-flatpak.sh` and its self-test now expect exactly these two variables.
   - `flatpak.yml` sets `OMRISS_FLATPAK_A11Y: holds`.
3. **A level-2 GUI script, `second-launch`.** While omriss runs with a document, start omriss with another
   file. Both windows stay, and the first window's tree is intact. Red proof: tao's `with_app_id` in a
   scratch build makes it fail.
4. **Red proofs on CI** (`flatpak.yml` on a `wip/` branch):
   - without the code: G5 fails;
   - without the variable: G5 fails;
   - both present: every RESULT passes.
5. **The rest:** the whole native GUI suite, `check-layout.sh`, the workspace tests, a CRLF clone, the
   licence notices and the deny policy.

Report: `.git-exclude/review-request/074-pr2c/README.md`.

## PR 3 (2026-12-23; does not hold the tag)

PR 2c is accepted (RFC-074 §22). Do PR 3 as RFC-074 §17 (the three screenshots), §19.3 and §20.1 say, except
the trailer check:
- **the evidence job**, on the release run and on dry runs. It never blocks the release, and it uses the
  manifest at its path, whoever wrote it;
- **`appstreamcli validate --strict`** in CI;
- **the pin check** in `release.yml`'s `verify`, a notice on a branch's dry run;
- **the `aarch64` measurement:** G1–G5 on an `aarch64` runner. Report the result; `flathub.json` is the
  owner's;
- **the three screenshots.**

**PR 3b, separately:** the trailer check (§20.1.1), ready to land in the same push as the owner's
manifest. Leave it uncommitted in a branch, or as a patch, and name it in the report.

**Never write or edit the Flathub manifest, `flathub.json`, or any submission text.**

Report: `.git-exclude/review-request/074-pr3/README.md`.

## PR 3 accepted; then 3c (2026-12-23; does not hold the tag)

Do RFC-074 §23:
1. **§23.1: screenshot 02 again.** No line is cut at any edge; the edge falls between groups.
2. **§23.2: `flatpak.yml` on both architectures for a tag** (`ubuntu-latest`, `ubuntu-26.04-arm`), and on
   x86_64 alone otherwise. Red proof: on a tag, a matrix with one leg missing fails `check-workflows.sh`,
   or a test of your choice.
3. **§23.3: G5 on Flatpak 1.14.6.** Report items 1–4 as measured, with no fix in `main`. A fix tried on a
   `wip/` branch is welcome.

PR 3b stays held. Never write or edit the Flathub manifest, `flathub.json`, or submission text.
Report: `.git-exclude/review-request/074-pr3c/README.md`.

## PR 3d: Flatpak 1.16 or later (2026-12-23; does not hold the tag)

Do RFC-074 §24.3:
- `--require-version=1.16.0` in the current manifest, with its reason;
- `check-flatpak.sh` and its self-test;
- the installation documentation, in English and Japanese.

**Red proof:** the line removed fails the check. On the 24.04 runner the install is refused, as measured.

Also do RFC-089 §10.1, the guard's reach into `tao`'s direct dependents. **That one is before the tag.**

PR 3b stays held. Never write or edit the Flathub manifest, `flathub.json`, or submission text.
Report: `.git-exclude/review-request/074-pr3d/README.md`, with RFC-089 §10.1 in it.

## PR 3e: the generator's download retried (2026-12-26; does not hold a tag)

Do RFC-074 §26: retry flags on the generator's `curl`, the checksum check
unchanged, a test with its mutation. PR 3b stays held. Never write or edit the
Flathub manifest, `flathub.json`, or submission text.
Report: `.git-exclude/review-request/074-pr3e/README.md`.

