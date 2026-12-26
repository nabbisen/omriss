# Release Checklist

This checklist must be completed before any public release of omriss.
Per RFC-042 §5, public release requires explicit confirmation from the
product owner. No automated process may bypass this gate.

---

## Pre-Release Gate

- [ ] All workspace tests pass: `cargo test --workspace`
- [ ] No open issues labelled `release-blocker`
- [ ] `CHANGELOG.md` entry written for this version. **Entries accumulate under
      `## [Unreleased]`, and that heading becomes `## [X.Y.Z] - YYYY-MM-DD` at
      the moment the tag is cut — the date is the release date and is never
      written in advance.** 0.17.0's entry was created months early carrying
      `2026-08-16`, which would have shipped as a false release date had it not
      been caught.
- [ ] **The AppStream release entry, in that same commit.**
      `packaging/linux/io.github.nabbisen.omriss.metainfo.xml` gets
      `<release version="X.Y.Z" date="YYYY-MM-DD"/>`, with the same date as the
      CHANGELOG heading and for the same reason: it is the release date, never
      written in advance. `scripts/build-linux-tarball.sh` refuses to build
      without it, so a forgotten entry stops the Linux job rather than shipping
      a package that claims to be the previous version.
- [ ] **Fresh screenshots.** `docs/assets/screenshot-01.png` to `-03.png` are what GNOME
      Software, KDE Discover, Flathub and the AppStream metainfo show: the Writing Area with the
      Document Map, the Settings dialog, and a Preview. Retake them from the release candidate
      before the tag with `scripts/gui/screenshot-store.sh` (English, Light, 1080×720, the
      repository's own fixture), and **look at each: no line may be cut at an edge** (the Settings dialog is
      taller than the window, so the script scrolls it, RFC-074 §23.1); an old one shows an interface the release no longer has
      (RFC-072 §10, RFC-074 §17). `scripts/check-metainfo.sh` (CI) holds the MetaInfo to
      `appstreamcli validate --strict` and to three screenshots that are files of `docs/assets`.
- [ ] **The screenshots are pinned to the release, in that same commit** (RFC-074 §20.1.2). Each
      `<image>` in the metainfo becomes
      `https://raw.githubusercontent.com/nabbisen/omriss/X.Y.Z/docs/assets/FILE`: the tag points
      at the commit that names it, so the listing shows that release's interface and no newer.
      `verify` refuses a real run without it (`scripts/release-facts.sh pin X.Y.Z`); a dry run of a
      branch says in a notice which image is not pinned yet.
- [ ] Version bumped in `Cargo.toml` workspace package
- [ ] RFC index up to date: `./scripts/check-rfcs.sh`
- [ ] **Both packages carry the licences** (RFC-089 §9.1, §9.4): `THIRD-PARTY-LICENSES.md`
      is current (CI's lint job; `scripts/third-party-notices.sh --check`), and in the
      dry run the Windows job's step "The licence files are in the package" and the
      Linux job's tarball listing show `LICENSE`, `THIRD-PARTY-LICENSES.md` and
      `COPYRIGHT-library.html`.
- [ ] Internal dependency versions match the release: the `version` of
      `omriss-core` and `omriss-ui` in `[workspace.dependencies]` is the minor
      being released, not `"0"`. That field is what a published package
      carries, and `"0"` lets a published crate resolve against a later,
      API-breaking 0.x.
- [ ] Package roles verified before publication:
      `omriss-core` is the publishable library package, and the `omriss` app
      package is **permanently** `publish = false` (RFC-062 §10.1).
- [ ] **The owner's authorization is recorded, in words, before the tag** (RFC-091 §8.2, RFC-042 §5). A release
      has no click and no second act: the owner's authorization to the architect is the one owner act. The
      architect writes it into the release's record (`.git-exclude/release/X.Y.Z/`) with the date and the
      owner's words, and only then pushes the tag. GitHub keeps no record of an approval, because there is
      none: only a pushed tag publishes, and a manual run is always a dry run.
- [ ] **The publish path can actually authenticate** (RFC-091 §4, §8). Nothing is published from a local
      machine, and no token is kept anywhere: crates.io and the Store are `release.yml`'s. The architect reads
      the setup from the outside, with `gh` and the crates.io API, **before every tag**, and does not ask the
      owner to check their own:
      1. `gh api repos/{owner}/{repo}/environments` lists exactly `github-release`, `crates-io` and
         `microsoft-store` (no `release-approval`), each with **no reviewer** and with
         `deployment_branch_policy.custom_branch_policies` true; and
         `gh api repos/{owner}/{repo}/environments/<name>/deployment-branch-policies` lists, for each, **one
         policy: type `tag`, name `[0-9]*.[0-9]*.[0-9]*`**. That rule is what refuses a job on a branch that
         names one of them, before any secret or token exists, and `release.yml` cannot enforce or read it.
         It matters most for `crates-io`: crates.io's trusted publisher names this repository, `release.yml` and
         that environment, so without the rule a `release.yml` edited on a branch could ask for a token;
      2. crates.io's trusted publishers for `omriss-core` and `omriss-ui` name this repository,
         `release.yml` and the environment `crates-io` (the owner's one-time setup,
         `.git-exclude/release/0.19.0/owner-one-time-setup.md`). Whether crates.io shows this without
         the owner's login is not known; if it does not, the first `crates` job is the proof, and it
         fails with its own name, before anything is published, if the publisher is missing;
      3. for the Store: either `STORE_PUBLISH` is unset or not `true`, in which case `store-check` says so and
         passes, `publish` is skipped, the MSIX is downloaded from the run and submitted by hand, and **that
         step is not done until someone does it**, or it is `true` and `gh secret list --env microsoft-store`
         lists all five secrets. Their values cannot be read, so whether they work is proved by the tag's own
         run: `store-check` signs in and asks for the app **before the GitHub Release, crates.io or the Store has
         anything**, and fails there if either is refused, or if a submission is already pending in Partner
         Center (`publish` would delete it, or fail after crates.io). It only reads. **The Store CLI is the one `scripts/msstore-cli.pin` names** (version, asset, SHA-256):
         both Store jobs install exactly that, over https from github.com, and unpack nothing whose bytes are
         not the pinned ones (`scripts/install-msstore.sh`, RFC-091 §8.9 d); the program that is handed the
         Store's secret is never "whatever `latest` is today". Moving the pin is a commit of its own, by a person
         who has looked at the release (the pin's comment says how to check the hash three ways). 0.17.0 was tagged with
         every Store secret unset: `verify` and `package` passed, the MSIX was built, and `publish` failed on a
         credential that was never there. A gate that checks the build but not the thing that ships it is only
         half a gate.
- [ ] **The GitHub Release can be created.** The `release` job runs on the `github-release`
      environment, which needs no secret (the workflow's own token has `contents: write` for that job
      only), accepts release tags only and has **no reviewer**.
- [ ] **Dry run, before the tag.** Actions → Release → *Run workflow*, with
      `tag` set to `main`. **Every manual run is a dry run**: there is no switch, and nothing to tick or
      untick. Every job must be green except `store-check`, `release`, `crates` and `publish`, which the
      event skips by design: a dry run publishes nothing, to GitHub, crates.io or the Store. **`package`'s step "The pinned Store CLI downloads, and its bytes are the pinned ones" must be green:** it is the rehearsal of the install the two Store jobs make (RFC-091 §8.10 a), the same script and the same pin, with no secret; a pin that rotted turns the dry run red here, not at the tag. **So must `package`'s step "The Store's "What's new" script runs on Windows, against fakes, and one real curl call":** it runs the script's cases and one call of the real `curl` in Git Bash on `windows-latest` (RFC-091 §8.14 b), so that `cygpath`, `find`, the temp folder and `curl -K -` with `-T` are tried before a tag reaches them; the Store's own answers are not, and stay the next tag's proof. **A dry run rehearses everything
      except the two facts that belong to the release day:** it needs `[Unreleased]`
      in the CHANGELOG to be non-empty, and reports a missing metainfo `<release>`
      as a notice. A real run keeps both strict: the dated CHANGELOG section and the
      metainfo entry are written in the tag commit. Download the `omriss-linux`
      artifact and check `sha256sum -c omriss-*.tar.gz.sha256`. (A branch is
      accepted only in a dry run, because the tag that holds these files does not
      exist until the tag's own run. A dry run of a tag that **exists**, from 0.19.0 on, checks that tag's
      dated CHANGELOG section and metainfo entry as strictly as a real run does, so the pipeline
      can be rehearsed right after a release, while `[Unreleased]` is empty; it uses that tag's own
      scripts, so a tag cut before the change keeps the old rule.)
- [ ] **`flatpak.yml` on the tag runs both architectures** (RFC-074 §23.2). The tag starts it by itself; it has two legs,
      `ubuntu-latest` (x86_64) and `ubuntu-26.04-arm` (aarch64), and both must be green: G1 to G5 hold on each, or
      Flathub's build on that architecture is not what was proven. Nothing else runs on arm; the plan is
      `scripts/flatpak-matrix.sh`, held by CI's lint job.
- [ ] **The Flathub evidence** (RFC-074 §19.3, §20). The job `flathub-evidence` runs on every run, dry
      runs included, and **never holds the release** (nothing waits for it, and its failure is a warning). It builds
      and lints the manifest at `packaging/flatpak/io.github.nabbisen.omriss.yaml` (the owner's file; no agent or job
      writes it) with this tag's own `cargo-sources.json`. Download the artifact `flathub-evidence`: `result.md`
      says whether it passed, which commit it is, and who wrote the manifest; `cargo-sources.json` is what the owner
      adds to the Flathub repository with the manifest's new `tag` and `commit`. **The submission and every update
      are the owner's hand** (Flathub's AI policy; nothing here opens a pull request on Flathub).
- [ ] **What follows the tag** (RFC-091 §4.2, §8). The tag's `release.yml` runs `verify`, `package`, `linux` and
      `windows-checks`, then `store-check`, and then, in this order: **the GitHub Release**; **crates.io**,
      `omriss-core` and then `omriss-ui`, by trusted publishing from the tag's tree with `--locked`
      (`scripts/publish-crates.sh`; a published version can never be deleted, only yanked); **the Store**, when
      `STORE_PUBLISH` is `true`. Each of the three needs every check directly. Nothing waits for a person. **The
      Store's step sets the listing's "What's new in this version" itself** (RFC-091 §8.12, §8.13): `msstore publish
      --noCommit` makes the draft and uploads the package, then `scripts/store-release-notes.sh` writes
      `omriss X.Y.Z. Release notes: <the GitHub Release's link>` into every language, reads it back (the text, the
      Id and the packages must be as written), uploads the CLI's own `Upload.zip` again, and commits last. A
      failure before the commit leaves the draft ours: rerun the tag's run. A failure after it says so, and then
      nothing is rerun before Partner Center has been looked at. The first release through this is the proof of it.
      The tag is pushed only after the architect has made the tag's own checks and a dry run of the same commit
      green. A job that fails leaves the others' results standing; a rerun of the tag's run keeps its event
      and skips what crates.io already has. Then confirm the README badges resolve: crates.io, docs.rs and
      deps.rs all point at `omriss-core`, and all three 404 until it is published.

---

## Data Integrity Tests (RFC-040, RFC-042 top criterion)

- [ ] Source-preservation golden tests pass
- [ ] Fixture catalog tests pass (all fixtures)
- [ ] Structural operation tests pass
- [ ] Undo round-trip tests pass for all operation types

---

## Artifact Matrix (RFC-037)

What a release actually produces, as of RFC-072 (0.18.0). Rows say what happens, not
what was once intended — the previous version of this table promised an
`omriss-X.Y.Z.tar.gz` that no part of the release process has ever built.

| Target | Artifact | How |
|---|---|---|
| Windows | `omriss-X.Y.Z.msix` | **built automatically** by `release.yml` on a bare-semver tag, after `cargo test --workspace` passes, and uploaded as a run artifact. **Submitted to the Store by the `publish` job** (from 0.19.0; the deferral of 2026-11-03 was reversed on 2026-12-07) when the repository variable `STORE_PUBLISH` is `true`, after `store-check`, the GitHub release and crates.io; otherwise by hand. The package holds the executable, the manifest, the assets, `LICENSE`, `THIRD-PARTY-LICENSES.md` and the toolchain's `COPYRIGHT-library.html`; the job lists them and fails without the last three |
| Any | crates.io: `omriss-core`, then `omriss-ui` | **by the `crates` job** (`scripts/publish-crates.sh`) at the tag, in that order, by trusted publishing, on a pushed tag, after the GitHub release; skips a version crates.io already has (RFC-091 §4.2) |
| Any | source archive of the tag | GitHub serves one for every tag; the release process does not build it |
| Any | GitHub release | **created by `release.yml`** (the `release` job) once `verify`, the Windows `package` job, the Windows checks, the Linux job and `store-check` have passed, on a pushed tag. Its title is the bare version, `X.Y.Z` — the same as the tag, with no product name and no label — and its notes are the tag's `CHANGELOG.md` section. Skipped in every manual run |
| Linux | `omriss-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz` and its `.sha256` | **built automatically** by the `linux` job (`scripts/build-linux-tarball.sh`, after `cargo test --workspace --locked`), uploaded as a run artifact and attached to the GitHub release. The binary, `LICENSE`, `THIRD-PARTY-LICENSES.md`, the toolchain's `COPYRIGHT-library.html`, `README.md`, the desktop entry, the 256×256 icon and the AppStream metainfo. The script unpacks the finished tarball and fails without the three licence files |
| Linux | Flatpak via Flathub | planned — RFC-074 |
| macOS | app bundle | **not planned.** No Mac has been available to build or test on, and RFC-038 forbids claiming a platform that has not been run |

Checksums apply to a downloadable binary. The Linux tarball is published with
its SHA-256 beside it on the GitHub release (`omriss-X.Y.Z-….tar.gz.sha256`,
one line in `sha256sum -c` format); the MSIX is distributed by the Store.

---

## Platform Smoke Tests (RFC-038)

Run the following workflow on each supported platform before release.
Record pass/fail and the OS version tested.

### Smoke Workflow

1. **Launch** — app opens without error
2. **Open** — open `crates/core/tests/fixtures/academic-paper.md` via Ctrl+O
3. **Overview** — top-level sections appear as heading cards
4. **Open the section** — press Enter on the first heading card
5. **Edit body** — type a word, confirm textarea is responsive
6. **Save** — Ctrl+S saves without error; status shows "Saved"
7. **Byte check** — open saved file in external editor; verify unedited sections unchanged
8. **Raw source** — Ctrl+` shows the full Markdown source
9. **Up one level** — Esc returns to overview
10. **Keyboard nav** — Tab + arrow keys navigate without trapping
11. **Search** — Ctrl+F opens search panel; type a query; result appears
12. **Close/reopen** — close and reopen the saved file; content intact

### Structured-Format Workflow (RFC-054, from 0.17.0)

Steps 1–12 exercise Markdown only. From 0.17.0 omriss also edits JSON, and a
release cannot be certified on a workflow that never opens the format the
release is for. Run these on each supported platform alongside the Markdown
workflow.

Use `crates/core/tests/fixtures/structured-sample.json`. It is formatted
deliberately badly — irregular indentation, `1.50`, `1e3`, `-0`, a duplicate
key, a `null`, and non-ASCII text — precisely so that step 17 can detect an
editor that reserializes the file instead of patching it. Do not tidy it;
`structured_fixture_smoke` fails if those constructs are removed.

13. **Open from the command line** — `omriss crates/core/tests/fixtures/structured-sample.json`
    opens with the Document Map populated (RFC-063). This is also the cheapest
    way to reach a rendered document for the remaining steps.
14. **Navigate** — click a text value, a number, a group, and a list; each shows
    its own editor or summary in the right panel. Confirm both `duplicate` keys
    appear as separate rows, and that `maintainer` (a `null`) is shown but its
    editor is unavailable
15. **Edit a value** — change a text or number value; the dirty indicator appears
16. **Invalid draft blocked** — type a non-number into a number field; an inline
    message appears, and navigating away is refused with the draft preserved
17. **Save** — Ctrl+S; then **inspect the file in an external editor**: only the
    edited value's bytes changed. Indentation, key order, and line endings
    elsewhere are untouched
18. **Undo** — the original bytes return *and* the edited node stays focused
19. **Container raw edit** — select a group or list, use "Show this part as
    text", replace it with valid JSON of the same kind, commit
20. **Malformed file** — open a `.json` with a syntax error: the app opens, the
    source is preserved, the Document Map is empty, and "Show plain file text"
    still works
21. **Markdown unaffected** — repeat steps 2–8 on a `.md` file in the same
    session

### Reduced Run for a CI-Covered Platform (from 0.17.0)

Steps 1–21 were written before CI ran the full suite on each platform. Where
`ci.yml` already runs `cargo test --workspace` on that platform — today Linux
and Windows — most of the steps re-check logic that CI proves on every push:
invalid-draft rejection, container raw edit, malformed-file recovery, undo
bytes, and (once the save round-trip test lands) byte preservation through the
real save path.

A human run on such a platform only needs to cover what automation cannot
reach: the WebView actually rendering, keyboard delivery inside the WebView,
the native file dialog, and switching files inside one running process.

**On Windows the reduced run A–I is the `windows-checks` job's** (from 0.19.0, RFC-091): it opens the
files through the real Open dialog, types, saves and reads the saved file; nobody does it by hand and
no step of this table asks the owner for anything. Read its results as in "Windows checks, by machine"
below. This table says what each check means; on Windows the job is the run.

The full 1–21 run remains required for a platform **without** CI coverage
(macOS today) and for the first release on any new platform.

**Before you start.**

| | |
|---|---|
| Fixtures | `crates/core/tests/fixtures/academic-paper.md` and `crates/core/tests/fixtures/structured-sample.json` |
| **Work on copies** | Checks C and F write to the file. Copy both fixtures somewhere scratch and open the copies. The tracked fixtures are the baseline every later run compares against, and `structured_fixture_smoke` fails if the JSON one is tidied |
| Check I needs a file you make | A small `.md` containing raw HTML — `<b>bold</b>`, a `<table>`, and ideally `<img src=x onerror="document.title='XSS'">`. If the window title stays "Omriss", no script ran |
| Windows | The whole run below is done by the `windows-checks` job, "The reduced run A to I" (RFC-091 §3.1). The copies, the fixture for check I and the comparison with the tracked fixtures are the job's |
| Check H | Run on Windows by the `windows-checks` job (see "Windows checks, by machine" below); nobody installs a Japanese Windows. If the job says `not-run` for it, record "not run" — not "passed" |
| Settings | Point the app at a throwaway config directory if you can, so the run does not read or write your real recent-files list |

| Check | What to do | Replaces |
|---|---|---|
| **A** | Launch. The toolbar and the Welcome screen appear. The Document Map stays empty until a file is open (RFC-048 layout). | 1 |
| **B** | Ctrl+O, open `academic-paper.md` through the dialog. Section cards appear. | 2, 3 |
| **C** | Click a card, type a word in the body, Ctrl+S. Status shows "Saved". | 4, 5, 6 |
| **D** | Try Esc, Ctrl+\`, and Ctrl+F, then type into the search field. Note which work. This checks `known-limitations.md`, so record what happened rather than pass/fail. | 8–11 |
| **E** | Without restarting, Ctrl+O and open `structured-sample.json`. Both `duplicate` keys show as separate rows. | 13, 14, 21 |
| **F** | Click **`scale`** (its value is `1e3`), change it to `2500`, Ctrl+S, then Ctrl+Z. The old value returns and stays selected. **Save again** and check the file in a text editor: `scale` reads `1e3` (a box that shows the old value is not proof; what a save writes is). Do the same once in a Markdown section. Type in the Search box and press Ctrl+Z: the document is unchanged. In the file, **`version` still reads `1.50` and `offset` still reads `-0`.** Those two are deliberately odd and are the canaries — an editor that reserialized the file instead of patching one value would have normalised them. | 15, 17, 18 |
| **G** | Close the app, reopen both files. The saved changes are there. | 12 |
| **I** | Open `crates/core/tests/fixtures/html_content.md` — a tracked fixture containing an HTML comment, `<em>` and a `<div>` block — and view the preview. The markup must show as **visible text**, never rendered. Live markup here is release-blocking (RFC-064). | — |
| **H** | omriss starts in Japanese when the display language is Japanese. **Windows: run by the `windows-checks` job** (below). | 22 |
| **J** | Typing in a large text area reaches the file (RFC-088; the loss was silent). Linux: see "Check J" below. **Windows: run by the `windows-checks` job** (below). | — |

Steps 7, 16, 19 and 20 have no human check here: CI covers them on this
platform. Step 17's byte inspection moves to an automated round-trip test
through `open_markdown_path` and `save_markdown`, run on `windows-latest`.

### Undo is the application's alone (0.18.0 D.1)

A WebView's own undo, run after the application's, changed what was in a text box, and the next
save wrote it. WebKitGTK has no such undo on Ctrl+Z, so an ordinary Linux run cannot see it:
`bash scripts/gui/build-engine-undo.sh /tmp/omriss-engine-undo`, then
`OMRISS_BIN=/tmp/omriss-engine-undo/omriss bash scripts/gui/regress-engine-undo.sh`.
On Windows, check F is the one that sees it.

From 0.18.0 E.1 the toolbar counts too. Click **Undo** when it has one step left, then press
**Ctrl+Y**: it redoes. A WebView that leaves the keyboard on nothing when a button disables
itself fails here; Linux's does not, so this is worth doing on Windows.

### Check J — typing in a large text area reaches the file (RFC-088, from 0.18.0)

Until 0.17.0, typing in a text area holding more than about 624 KB (less on Windows, where the
limit may be about 120 KB) never reached omriss: the text showed, Save wrote the old text and said
"Saved". The fix is in two layers, and the release candidate proves both. **The guard is blind, not
wrong, if its page script is missing** (RFC-088 §10), so only a run shows it is working.

**Linux** (needs `niri`, `xdotool`, a focused window; see `scripts/gui/README.md`). On the release
candidate's `target/release/omriss`, from a clean checkout of the tag candidate:

1. `bash scripts/gui/regress-large-input.sh 1 5` — one real keystroke into the plain file text (at
   0.9 MB, the largest round size it still lets you edit) and into a section of 1 MB and of 5 MB:
   every typing case ends `ok: exactly one "x" in the file`. The plain file text above 1 MB is
   read-only (RFC-068 §14), so for 1 MB and 5 MB the script checks that it says why and offers no
   Edit button (`raw-limit` cases).
2. The guard on its own, with the cause put back. Build the two scratch binaries (the first build
   compiles everything and takes minutes; it builds the committed tree and does not touch yours):
   `bash scripts/gui/build-lost-events.sh /tmp/omriss-lost` and
   `bash scripts/gui/build-lost-events.sh --read-fails /tmp/omriss-lost-nofix` (each writes a file
   named `omriss` into the directory). Then
   `OMRISS_BIN=/tmp/omriss-lost/omriss bash scripts/gui/regress-large-input.sh 1` (the guard recovers: the
   "x" is in the file) and
   `OMRISS_EXPECT=refused OMRISS_BIN=/tmp/omriss-lost-nofix/omriss bash scripts/gui/regress-large-input.sh 1`
   (Save is refused with the message, the file is untouched, nothing says "Saved").

**Check J, Windows** is run by the `windows-checks` job, "Check J, a large text": a 1 MB and a 100 KB
text; real keystrokes; the characters are in the saved file once, after close and reopen too, and
"Your latest typing has not reached omriss" never appears (see "Windows checks, by machine"). No one
types.

### Typing stays where it was typed (RFC-090, from 0.18.1)

A render could write an older text back into a box while the user typed: letters were lost or
landed at the end, and the file said the same, so nothing showed it. Linux is checked on the
release candidate by the matrix in RFC-090 §5, and typing that crosses a write (§8.1) by
`regress-late-typing.sh` on both builds of `build-late-typing.sh` (see `scripts/gui/README.md`);
Windows by the `windows-checks` job (see "Windows checks, by machine"): the fast-typing step (a
sentence at the start of a long section at 12, 40 and 60 ms between keys, idle and held to one busy
core; the saved file compared byte for byte, also after close and reopen) and the Japanese step (a
word started at the start of a section, converted with Space, Ctrl+S, and typing on; whole and in
order). No one types.

### Windows checks, by machine (RFC-090 §11, from 0.18.1)

`release.yml` calls `.github/workflows/windows-checks.yml` on `windows-latest` with the `omriss.exe`
its `package` job built and put in the MSIX (the same bytes: the hash is in both logs). **The release
waits for it**, a dry run runs it too, and a failed step stops the release. Nothing here asks the
owner to type; the owner's part of a release is the authorisation and the Store submission.

| Step of the job | RFC-090 §11 | What a pass means |
|---|---|---|
| Fast typing stays where it was typed | 1 | twelve runs (12, 40, 60 ms: each three times idle, and once with the application held to one busy core): the file is the original with the sentence at the start, byte for byte, also after close and reopen |
| Check J, a large text | 3 | `big.md` (1 MB) and `normal.md` (100 KB): the typed characters are in the file once; the refusal never shows |
| Japanese typed through the input method | 2 | the Microsoft Japanese input method installed by the job: a word composed and converted at the start of a section, saved while it is still being converted, then typing on: the word and what follows are at the start, whole, in order. The save is a posted Ctrl+S (see below) |
| The reduced run A to I (from 0.19.0) | RFC-091 §3.1 item 1 | A to G and I of the table above, each with its own result: launch; open through the **real Open dialog** (UI Automation finds the dialog, the keys are real); a word typed and saved (the file differs only by that word; "Saved", no unsaved marker); check D **recorded, not judged**; a second file opened in the same process (both `duplicate` keys are rows); `scale` changed, saved, undone, saved again (`1e3` is back; `version 1.50` and `offset -0` intact); both files reopened; raw HTML in the preview is **text** (no live `b`, `em`, `table`, `img`, `div`; the window title never `XSS`). A failed check stops the run; the checks after it say `not-run`. It ends by comparing the tracked fixtures with their hashes from before: the run works on copies |
| The file dialog (from 0.19.0) | RFC-091 §3.1 item 2 | the real dialog: **open** a file; **Cancel** (Escape) leaves the document, its title and the file as they were; **Save As** with a new name writes the same bytes to the new file and the title follows; **Save As with a name typed without an extension** is saved with the default one (`noext` becomes `noext.md`). These are the checks `rfd` 0.18 must keep green |
| Z undoes and Y redoes on every layout (from 0.19.0) | RFC-081 §8; RFC-091 §3.2 | with each layout loaded on the window, **US** (the control), **German QWERTZ**, **French AZERTY** and **Japanese** (Microsoft IME, direct input): typing in the Writing Area, then Ctrl + the key that prints Z (a physical key at the US Y position on German, at the US W position on French) takes it back, and Ctrl + the key that prints Y brings it back. The page's own keydown log is read first (`z/KeyY`, `y/KeyZ`, ...): a layout that did not take effect for the page is a **record**, never a pass. On Linux: `scripts/gui/regress-commands.sh` (every Quick Actions command chosen from Quick Actions, and the keys), and the `palette` case of `scripts/gui/regress-input-method.sh` (a Return that confirms a conversion runs nothing). Each fails on a build from before this change |
| A damaged settings file is never lost (from 0.19.0) | RFC-083 §10 | two damaged files, each started with a document, used and restarted: **not TOML** (and not text): the notice says the old file is kept as `settings.toml.bak` and gives its path; `.bak` holds the damaged bytes **exactly**; the new `settings.toml` is whole TOML; opening a document and hiding the map leave `.bak` as it was and save the map choice; Dismiss removes the notice; a restart has none and keeps the map hidden. **One wrong value** (a text size that is a string) with a chosen language `ja` and a key from a newer omriss: the notice names the text size **in Japanese** (the chosen language wins over the computer's); line wrap, the language and the unknown key are kept; the wrong value is the default. The same on Linux: `scripts/gui/regress-settings.sh` (damaged, repaired, and mode 000), which must fail on a build from before this change |
| Remote images wait for the reader (from 0.19.0) | RFC-091 §3.2 item 4; RFC-064 §9e.7 | a document with the five image kinds (`http:`, `https:`, `//host`, `\\host`, a relative path) is opened and its preview shown: the four remote kinds are **boxes that say "Remote image not loaded"** with their alt text and address as text, and the notice counts four and offers **Load remote images**; the page's network events (DevTools) show **no request to the image host in 10 s**; after the button the notice says the images are loaded, the placeholders and the button are gone, and **the `http:`, `https:` and `//host` images were asked for** (the backslash kind is **recorded**: whether WebView2 asks for `\\host\x` is its own parsing). The relative image is **recorded, not judged** (RFC-064 §9e.8). The same check on Linux: `scripts/gui/regress-remote-images.sh`, which must fail on `build-remote-images.sh`'s build |
| Text size, forced colors and the contrast themes (from 0.19.0) | RFC-091 §3.1 items 3 and 4 | **recorded, not judged**: the computed `font-size` of the body, the section text and the heading with Windows' text scale at 100 % and 150 %; whether `forced-colors: active` is true under a contrast theme; a screenshot under each contrast theme the runner has (the runner has the four classic High Contrast themes, not Aquatic, Desert, Dusk and Night sky: the result names them as missing) |
| With Japanese as the display language, omriss starts in Japanese | 4 (check H, step 22) | the start screen is in Japanese with no saved language. **On `windows-latest` this has so far always been `not-run`**: the runner's display language stays English |

**How it types and reads.** Every key and every click is a real input event (`SendInput`). The page is
read, never written, through WebView2's DevTools port (a rectangle, the focus, the text of the field,
the status line): UI Automation sees nothing inside the page. The saved file is the proof of every
check. **One exception:** with the Japanese input method converting a word, a real Ctrl+S never
reaches the page (the input method takes it and moves its own cursor left; the same in a plain Edge
page and in 0.18.0), so the job presses Ctrl and posts the S to the page's window.

**How to read it.** The run's summary lists each check with `pass`, `FAIL`, `not-run` or `record` and what was
seen (`record` is a measurement or a note for the architect: nobody judges it, and it never fails the job); the artifact `windows-checks` holds a log and a screenshot of each run (the log has, for the Japanese step, the events the page saw). `FAIL` and a `not-run`
of any of the steps above but the last block the release. `not-run` of the last (the runner cannot be given a Japanese
display language) is for the architect to decide; it is not a hand step.

**The proof that it can fail:** run the workflow by hand (`workflow_dispatch`) with `binary-ref`
`0.18.0`. The fast-typing step fails in every run (three of three, at 40 ms idle each of its three
tries: only the first letters of the sentence reach the file), and the Japanese step fails in most
(the caret jumps to the end of the document after the save, so what is typed next lands there). The
run links are in `.git-exclude/review-request/090-windows-checks-2/README.md`. When the typing step
ever does not fail on 0.18.0, the checks have lost their teeth.

### Windows-Only Step (from 0.17.0)

22. **OS language** — with Japanese as the display language and no saved language
    preference, omriss starts in Japanese. **Run by the `windows-checks` job**, the
    last step (see "Windows checks, by machine"); if the runner cannot be given the
    language it says `not-run`, and the step is not recorded as passed.

### Release-Blocking Failures (RFC-038 §4)

Any of the following block release:

- app fails to launch on a supported platform
- open/save corrupts unrelated bytes in the Markdown file
- **open/save corrupts unrelated bytes in a JSON file** — step 17
- Ctrl+S / Cmd+S cannot save
- keyboard navigation traps the user (no Esc/Tab escape)
- save failure falsely reports success
- **typing that does not reach the file** — a character typed in a large text area missing after
  Ctrl+S (check J), or "Saved" shown while typing is unsaved (RFC-088 §10)
- documented source-preservation invariant violated
- **a malformed structured file loses or rewrites the user's source** — step 20

### Smoke Test Evidence

Record one block per platform. "Steps completed" must name the ranges actually
run — `1–12` alone means the structured-format workflow was not exercised, and
from 0.17.0 that is an incomplete smoke test, not a passing one.

```
OS: Windows
Version: Windows 11 Home 25H2
Artifact: ~~omriss-X.Y.Z.tar.gz~~ Commit `ec667eb1c6f25c6cab32d0bea4819de72e377a60` used via `cargo run --release -p omriss`.
Fixtures: ~~copies of crates/core/tests/fixtures/{academic-paper.md, structured-sample.json}~~
          ~~plus the hand-made raw-HTML file for check I~~
The checked out project was used.
Date: 2026-11-03
Tester: nabbisen (owner)
Steps completed: A-H in the table's order, which is A, B, C, D, E, F, G, I, H
                 — all nine checks, including I (raw HTML) and H (Japanese UI,
                 run on a Japanese-language Windows install rather than
                 recorded as not run).
Failures (if any): none release-blocking. Two findings from check D, both
                 recorded against RFC-059 §6.2a and §6.2b and dispositioned to
                 0.18.0: shortcuts stop working after a save, and Ctrl+F opens
                 the search panel without focusing its field.
Sign-off: nabbisen (owner), 2026-11-03
```

### Evidence — 0.18.0, Linux

```
OS: Arch-based (CachyOS), Linux 7.3.x x86_64, niri (Wayland) with XWayland; the app on the X11 backend
Version: omriss 0.18.0, release build (`cargo build --release -p omriss --locked`) of the release
         candidate (the commit "0.18.0 E: the toolbar undoes like the keys; an insertion that would not
         add its section is refused")
Artifact: target/release/omriss, a source build, not the packaged tarball
Fixtures: copies of crates/core/tests/fixtures/{academic-paper.md, structured-sample.json, html_content.md},
          plus the hand-made raw-HTML file of check I. The tracked originals were never opened: `sha256sum` before
          and after are identical and `git diff` is empty.
Date: 2026-12-04
Tester: dev-team model, with real input (xdotool into the WebView, wtype into the native file dialog, AT-SPI to
        read the screen): `scripts/gui/reduced-run.sh` (A–G, I and the Linux variant of H) and
        `scripts/gui/regress-large-input.sh` with its two scratch builds (J)
Steps completed: A, B, C, D, E, F, G, I (all through the real Open dialog where a file is opened by Ctrl+O),
                 J on Linux (J1 the release build, J2a the guard recovering, J2b the guard refusing),
                 and the Linux variant of H (ja_JP.UTF-8, empty config: Japanese). NOT the checklist's H
                 (Japanese Windows) and NOT the Windows-only step 22: those are the owner's.
                 The Document Map toggle (RFC-087 §8) was run separately: "« Hide" and the "» Map" strip by
                 mouse and keyboard, focus, write and save while hidden, unapplied typing kept, Quick Actions,
                 restart (remembered), Welcome, Japanese at 640px; and with the map hidden a broken .json says
                 why above its text, once.
                 In the overview (RFC-087 §9.4), by real keys: Enter on each toolbar button, « Hide and the strip
                 did that button's job and opened no card; Enter on a card and on the window opens the selected one.
                 Section D: the engine-undo check (`scripts/gui/regress-engine-undo.sh`, on its scratch build, all
                 four steps; on the code before the fix with the same engine undo, steps 1 and 4 fail and the file
                 holds 1.50 where the application restored 25); the paper opens with its title unfolded in the map;
                 Search closes on a new document and reopens with its query.
                 Section E: Undo clicked (and entered) on the toolbar until it greys out, then Ctrl+Y redoes;
                 Ctrl+Z on a toolbar button; Quick Actions' Undo and Redo; "Add section" in a file ending inside
                 an unclosed fence says why, in both languages, and the file is untouched.
Failures (if any): none. Check D, recorded: Esc zooms out one level; Ctrl+` opens and closes the plain file
                 text; Ctrl+F opens Search with focus in the field and typing reaches it without a click
                 (the 0.17.0 limitations of §6.2a and §6.2b are gone). Three reduced runs, all clean; no WebKit core dump in any of these runs.
                 One tooling finding, not a product failure: `xdotool key` with several keys types 12 ms apart
                 and drops 3–4 of 75 letters in a section's text area (none of 750 at 30–150 ms); the harness now
                 types sequences at 40 ms (scripts/gui/README.md, "Known traps").
Sign-off: (owner)
```

---

## Unsigned Build Policy (RFC-037)

Early releases are not code-signed. Documentation must explain:

- **macOS**: Right-click → Open to bypass Gatekeeper on first run.
- **Windows**: SmartScreen may warn; click "More info" → "Run anyway".
- Verify the SHA-256 checksum against the release page before running.

---

## Release Notes Template (RFC-037)

```markdown
## omriss vX.Y.Z — YYYY-MM-DD

### Highlights
...

### Data Integrity Notes
All source-preservation tests pass. No known data-corruption issues.

### Known Limitations
- Raw source editing: read-only in this release.
- No plugin system.
- No collaboration features.
- Unsigned builds: see RELEASE_CHECKLIST.md for verification steps.

### Platform Notes
- Tested on: [OS list]
- Not tested on: [OS list]

### Checksums
sha256: [hash]  omriss-X.Y.Z.tar.gz
```

---

## Final Sign-Off

Release requires confirmation from the product owner before publication.
Automated CI may produce artifacts; only the product owner may authorise
their public distribution.

**Sign-off:**
```
Product owner: nabbisen               Date: 2026-11-03
Technical reviewer: architect         Date: 2026-11-03
```

The product owner authorised publication on 2026-11-03 and instructed the
architect to record the line; the words above were typed by the architect, not
by the owner. Noted because the two signatures exist so that one actor cannot
self-certify, and a reader deserves to know which part of that was satisfied by
instruction rather than by hand. The authorisation itself is the owner's: the
tag, both crates.io publishes and the GitHub release were each separately
authorised by them.

### Technical reviewer's record — 0.17.0

What was verified, so the signature means something specific:

| | |
|---|---|
| Gates, re-run at `6c0d59f` | `cargo test --workspace` 528 passed / 0 failed / 1 ignored; `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `scripts/check-rfcs.sh` passed; `mdbook build docs` clean |
| Version consistency | `Cargo.toml` 0.17.0, `AppxManifest.xml` `Version="0.17.0.0"`; `release.yml`'s verify job gates the tag against both |
| Platform runs | Linux reduced run A–I (dev team, Task 015/016); **Windows reduced run A–I by the owner on Windows 11 Home 25H2 with Japanese as the primary language**, so check H ran rather than being recorded as not run. macOS not run — and the artifact matrix no longer claims it |
| Findings from those runs | two, both from check D, both documented limitations with keyboard-reachable recovery, both dispositioned to RFC-059 §6.2a/§6.2b. No release-blocking condition from `RELEASE_CHECKLIST.md`'s own list was observed on either platform |
| Data-integrity work | RFC-065's seven boundary defects plus §2.7–§2.9, each reproduced by the architect before acceptance and each covered by a test that fails against the old code. The `#` predicate family is closed by construction: every `'#'`, `b'#'` and `0x23` in `crates/core/src` is classified in RFC-065 §2.9 |
| The one ignored test | `split_section`'s property, `#[ignore]`d with RFC-070 named as its owner, per RFC-066's criterion 6 |

**Not verified, and not claimed:** macOS, the packaged MSIX as installed from
the Store (the Windows run used `cargo run --release`), and script execution in
the preview under WebView2 (RFC-064 §9b explains why the escaping evidence
still carries).
