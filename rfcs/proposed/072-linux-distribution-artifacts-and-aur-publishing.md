# RFC-072: Linux Distribution Artifacts and AUR Publishing

**Project:** omriss — Omriss Editor
**Milestone:** M13 — distribution (0.18.0)
**Status.** Proposed — **AUR publishing withdrawn by the owner (2026-11-30, §14); Linux distribution goes through Flathub (RFC-074).** What remains of this RFC, and ships in 0.18.0: the Linux tarball with its checksum on a GitHub Release created by CI, and the desktop entry, icon and AppStream metainfo (which Flathub reuses). Moves to `done/` when the 0.18.0 tag produces that release.
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, release engineer
**Depends on:** RFC-037, RFC-042
**Related RFCs:** RFC-035, RFC-038, RFC-064, RFC-074

---

## 1. Summary

The owner has registered two AUR packages —
[`omriss`](https://aur.archlinux.org/packages/omriss) (build from source) and
[`omriss-bin`](https://aur.archlinux.org/packages/omriss-bin) (prebuilt binary).
Neither can be populated correctly from this repository as it stands.

This RFC makes Linux a first-class distribution target: a published binary
artifact with a checksum, the desktop integration files a Linux package is
expected to install, and **both AUR packages updated by CI on tag** rather than
by hand.

## 2. Prerequisite: `Cargo.lock` must be committed

This is not a preference. The [Arch Rust packaging
guidelines](https://wiki.archlinux.org/title/Rust_package_guidelines) specify
`cargo fetch --locked` in `prepare()` and `cargo build --frozen --release` in
`build()`. `--locked` **fails when the lockfile is absent**, and the documented
workaround — adding `cargo update` — is explicitly accepted only for VCS
packages, with the wiki noting the result "will not be a fully reproducible
build because the dependencies will be resolved at build time."

`Cargo.lock` is currently gitignored (`.gitignore:8`), so it is absent from the
git tag tarball a source PKGBUILD fetches. Without it, `omriss` either cannot
follow the guidelines or ships a knowingly non-reproducible build.

This is the fourth consumer to need it: CI cannot pass `--locked`, the Store
MSIX is not reproducible from a tag, the 0.17.0 audit flagged it
(AUDIT-0170-017), and now the AUR source package requires it. The stock comment
above the ignore line states the rule — commit the lockfile for a workspace that
ships a binary.

**This RFC cannot be implemented without it.** The decision is the owner's.

## 3. What is missing today

| Needed | Present? |
|---|---|
| Linux x86_64 binary on a GitHub release | **No.** The newest release is `0.6.1` (2025-02-08), under the former name `layered`. The last 46 tags have no release at all. |
| Published `sha256sum` | **No.** `README.md` tells users to verify one; none is published (AUDIT-0170-016). |
| `.desktop` entry | **No.** `packaging/` contains only `windows/`. |
| Linux icon | **No.** Only Windows tile PNGs. |
| `LICENSE` file | **No**, despite `Cargo.toml` declaring Apache-2.0. |
| `Cargo.lock` | **No** — §2. |

Note the shape of the regression: release `0.6.1` published
`layered-linux-x64-gnu-0.6.1.tar.gz`, `layered-macos-arm64-0.6.1.tar.gz` and
`layered-windows-x64-0.6.1.zip`. Three-platform artifacts existed and were lost,
presumably in the RFC-047 rename. **Rebuilding this in CI rather than by hand is
the point of §5** — a manual process already failed once, silently.

## 4. Desktop integration

### 4.1 `.desktop` entry

`packaging/linux/io.github.nabbisen.omriss.desktop`, installed to
`/usr/share/applications/io.github.nabbisen.omriss.desktop`.

**Named after the Flatpak application ID, deliberately** (RFC-074 §4.1, owner
decision of 2026-10-21). Flathub requires the desktop entry, icon and MetaInfo
to carry the application ID, and shipping one canonical name upstream beats a
rename step inside the Flatpak build that breaks silently when someone edits
the wrong copy. `Icon=` resolves through `hicolor` either way, so this costs
the AUR package nothing.

```ini
[Desktop Entry]
Type=Application
Name=Omriss
Comment=A text editor that helps clarify ideas and refine them, layer by layer
Exec=omriss %f
Icon=io.github.nabbisen.omriss
Terminal=false
Categories=Office;TextEditor;Utility;
MimeType=text/markdown;application/json;
StartupWMClass=omriss
```

`%f` (single file) rather than `%F`: omriss opens one file per process
(RFC-063), and `%F` would promise multi-file handling it does not have until
RFC-057.

### 4.2 File associations: handler, never default

`MimeType=` registers omriss as *an* option under "Open With". It does **not**
make omriss the default handler — that requires a `mimeapps.list` entry, which a
package must not write on the user's behalf.

This is deliberate and must stay that way. Claiming `application/json` as
default would silently take `.json` away from a developer's existing editor,
which is a hostile surprise on exactly the machines most likely to install from
the AUR. Owner-approved 2026-10-21.

The packaging must not run `xdg-mime default` or install a `mimeapps.list`.

### 4.3 Icon

`packaging/linux/io.github.nabbisen.omriss.svg` installed to
`/usr/share/icons/hicolor/scalable/apps/io.github.nabbisen.omriss.svg`
(§4.1's naming rule).

Prefer SVG. The existing Windows assets are fixed-size tile images in the wrong
aspect ratios for `hicolor`; if no vector source exists, install
`StoreLogo.png` resized into `256x256` and say so, rather than scaling tile art
into the wrong boxes.

### 4.4 `LICENSE`

~~Add the Apache-2.0 text as `LICENSE` at the repository root.~~
**Already done (corrected 2026-11-01).** `LICENSE` is tracked at the root — 201
lines of Apache-2.0, added in `6f558c6`. This section was written against an
earlier tree and was stale by the time it was published; what remains is only
to *install* it, at `/usr/share/licenses/omriss/LICENSE` for the AUR package
and at `/app/share/licenses/$FLATPAK_ID/` for Flatpak (RFC-074 §5.4).

### 4.5 AppStream metadata

`packaging/linux/io.github.nabbisen.omriss.metainfo.xml`, installed to
`/usr/share/metainfo/`. Specified in **RFC-074 §6**, which Flathub requires it
for; it is listed here because GNOME Software and KDE Discover read it for
natively installed packages too, so the AUR package installs the same file. It
is not duplicated in this RFC.

## 5. CI: build, publish, and update the AUR

### 5.1 Linux release job in `release.yml`

A job alongside `package`, on `ubuntu-latest`, producing:

```text
omriss-<version>-x86_64-unknown-linux-gnu.tar.gz
omriss-<version>-x86_64-unknown-linux-gnu.tar.gz.sha256
```

The tarball contains the release binary, `LICENSE`, `README.md`, the `.desktop`
file, and the icon, so `omriss-bin`'s `package()` is a copy rather than a
reconstruction.

Build with `--locked` once §2 lands.

### 5.2 Create a GitHub Release

`release.yml` currently ends at the Store. It must also create a GitHub Release
for the tag and attach §5.1's artifacts. `omriss-bin`'s `source=` points at that
URL, so the release is the package's actual dependency — not a courtesy.

### 5.3 AUR publish job

One job per package, `needs:` the release job, using
[`KSXGitHub/github-actions-deploy-aur`](https://github.com/KSXGitHub/github-actions-deploy-aur).
Required inputs are `pkgname`, `pkgbuild`, `commit_username`, `commit_email` and
`ssh_private_key`; `updpkgsums` (default `false`) regenerates checksums, and
`test` (default `false`) can build-test the package before pushing.

PKGBUILD templates live in the repo, at `packaging/arch/omriss/PKGBUILD` and
`packaging/arch/omriss-bin/PKGBUILD`, with `pkgver` substituted at publish time.
The AUR repository is a publish target, not the source of truth — otherwise the
packaging drifts from the code that produced it, which is how the `layered`
artifacts were lost.

### 5.4 Security: same posture as the Store job

The SSH key can push to the AUR, so it is release-grade credential:

- a **dedicated** key pair generated for CI, never the owner's personal AUR key;
- stored as an **environment** secret on a protected environment with required
  reviewers, not a repository secret — repository secrets are readable by any
  workflow on any branch;
- the action **pinned to a commit SHA**, not a moving tag. It runs with that key
  in scope.

This mirrors RFC-064 §9's reasoning and `release.yml`'s existing `TODO` about
pinning the Store publisher action.

### 5.5 Dependencies for the source package

Verified present in Arch's repositories at the time of writing:

| Package | Provides |
|---|---|
| `webkit2gtk-4.1` | WebKitGTK and JavaScriptCore 4.1 |
| `gtk3` | GTK 3 |
| `xdotool` | `libxdo` |
| `openssl` | OpenSSL |

`depends` for both packages; `rust` and `pkgconf` as `makedepends` for `omriss`
only. `omriss-bin` needs no toolchain and should declare
`provides=('omriss')` / `conflicts=('omriss')`.

## 6. Non-goals

1. **Not macOS or Windows artifacts.** Those are a separate decision. This RFC
   is Arch Linux, because that is what was asked for.
2. **Not `aarch64`.** x86_64 only unless the owner asks otherwise.
   `PLATFORMS.md` invites community ARM work; nothing here blocks it.
3. **No Flatpak, Snap, AppImage, or `.deb`.** One channel done properly first.
4. **No default MIME handler** — §4.2.
5. **No omriss app on crates.io.** `crates/app` is `publish = false` (RFC-062)
   and stays so; `cargo install omriss` is not a supported path, which is
   precisely why a source PKGBUILD must build from the tag tarball.

## 7. Validation and test plan

- `makepkg --clean --cleanbuild` succeeds for both packages on a clean Arch
  container, from the published artifacts of a real tag.
- `namcap` reports no errors on either `PKGBUILD` or the built package.
- The installed app appears in the desktop application menu, and its icon
  renders.
- Opening a `.md` file through "Open With" launches omriss with that file; the
  system default handler for `.md` and `.json` is **unchanged** after install.
- `sha256sum -c` verifies the published tarball.
- `pacman -R` removes every installed file, leaving nothing behind.

Dry-run the AUR job against a scratch package name before pointing it at the
real ones. A bad force-push to the AUR is visible to every Arch user.

## 8. Acceptance criteria

1. A tag publishes a GitHub Release with a Linux x86_64 tarball and its
   `sha256sum`, produced by CI.
2. Both AUR packages are updated by that same workflow, with no manual step.
3. `makepkg` and `namcap` pass for both, verified on a clean Arch system.
4. The desktop entry and icon install correctly; no default MIME association is
   claimed.
5. `LICENSE` is present at the repository root.
6. `RELEASE_CHECKLIST.md`'s artifact matrix and RFC-037's §3 reflect what is
   actually produced — the audit found three documents describing three
   different releases (AUDIT-0170-016), and this must not add a fourth.
7. `README.md`'s checksum instruction is true.

## 9. Against today's tree, and the decisions (2026-11-28)

**Done since this RFC was written:**
- **§2: `Cargo.lock` is committed.** `.gitignore` says so, and CI can pass
  `--locked`.
- **§4.4: `LICENSE` is tracked.**

**Still missing:**
- `packaging/linux/` and `packaging/arch/`;
- a Linux job in `release.yml`;
- a GitHub Release created by CI. `RELEASE_CHECKLIST.md` still has it
  created by hand.

**Decisions:**

1. **Icon.** There is no vector source. `packaging/windows/Assets/StoreLogo.png`
   is 300×300: scale it **down** to 256×256 and install it as
   `hicolor/256x256/apps/io.github.nabbisen.omriss.png`. That is a reduction,
   so §4.3's warning about scaling art up into the wrong box does not apply. An
   SVG replaces it if the owner provides one.
2. **AppStream metadata** is written now, to RFC-074 §6's specification,
   because the AUR package installs it (§4.5). RFC-074 reuses the same file.
3. **The GitHub Release is created by CI**, titled with the bare version
   (`X.Y.Z`), the same rule as by hand. It attaches the Linux tarball and its
   `.sha256`. Release notes come from the tag's `CHANGELOG.md` section. Once
   this works, `RELEASE_CHECKLIST.md`'s by-hand row goes.
4. **Nothing reaches the AUR or creates a release until the owner has run
   it.** The release job has a dry-run mode, a `workflow_dispatch` input,
   that builds and uploads the artifacts but creates no release and pushes
   nothing. The AUR jobs run only on a protected environment (§5.4) and are
   skipped, not failed, until the owner turns them on. They use the same
   `vars` switch pattern as the Store job (`AUR_PUBLISH`).
5. **The PKGBUILDs are verified locally before CI publishes anything:**
   `makepkg` in a clean chroot (`extra-x86_64-build` or an equivalent clean
   container) and `namcap`, from a tarball built exactly as the CI job builds
   it.

**What only the owner can do** (RELEASE_CHECKLIST gains these steps):
- generate a dedicated CI key pair and register its public half on the AUR
  account;
- create the protected environment with required reviewers;
- put the private key on that environment;
- set `AUR_PUBLISH`;
- run the dry-run, and choose the scratch package name for the AUR dry run
  (§7).

## 10. Decisions on PR 1 (2026-11-28)

Accepted. Both packages build in a clean Arch container. `namcap` reports
no errors, `pacman -R` leaves nothing behind, and the tarball is
reproducible byte for byte.

**§4.2 was not fully true, and the owner has decided.** The package writes no
`mimeapps.list`. But a user who has never chosen a default gets the
alphabetically first handler from `mimeinfo.cache`, and
`io.github.nabbisen.omriss.desktop` sorts before GNOME Text Editor and Kate. A
desktop entry has no priority field. **Owner, 2026-11-28: Markdown only.**
- `MimeType=text/markdown;`.
- `.json` is never claimed, so a developer's JSON editor cannot be displaced.
  JSON opens from inside omriss, or with "Open With → Other application".
- For `.md` the same rule still holds, so the docs say it plainly: on a system
  with no chosen Markdown default, the desktop may pick omriss, and how to
  change that.

**Corrections, made first in PR 2:**
1. **Categories:** `Utility;TextEditor;`, in the desktop entry and the
   metainfo. `TextEditor` belongs under `Utility`, and `Office` was a second
   main category (the `desktop-file-validate` hint).
2. **The metainfo's second paragraph** promises more than
   `source-preservation.md` does ("never", "only the bytes"). It becomes:
   *"omriss keeps your file as you wrote it: an edit changes the text you
   edited, and the rest of the file, including its line endings and
   formatting, stays as it was."*
3. **The screenshot is current at release.** The present one shows an older
   UI. A fresh screenshot of the release candidate replaces
   `docs/assets/screenshot-01.png` before the tag. `RELEASE_CHECKLIST.md`
   gains the step, beside the metainfo `<release>` entry that is dated in the
   same commit as the CHANGELOG heading.

**Accepted as built:**
- no `check()` in the source package;
- the licence directory named after each package (the Arch convention);
- the implicit dependencies `namcap` warns about left unlisted, because they
  come through `webkit2gtk-4.1` and `gtk3`.

## 11. Decisions on PR 2 (2026-11-28)

Accepted:
- §10's corrections are in. The validators are clean, and JSON is shown never
  to be claimed.
- The Linux job, the `release` job and the dry-run mode are in, with every
  action pinned. The metainfo starts "Omriss keeps…", because AppStream asks
  for a capital first word.

The dev team's three calls:

1. **A dry run may name a branch.** Accepted. Without it, the rehearsal could
   only run after the tag it rehearses. A real run still requires tag =
   `Cargo.toml` version.
2. **The `release` job runs on the `github-release` environment.** Accepted:
   RFC-042 §5 puts the owner's confirmation in front of anything public, and a
   pushed tag would otherwise publish by itself. The owner gives it a required
   reviewer.
3. **The Store job not waiting for Linux: reversed.** A version is published
   everywhere CI publishes it, or nowhere. `publish` needs `linux` and
   `release`, so a Store submission never exists without its GitHub Release.
   This goes in PR 3.

**Also in PR 3:**
- the Linux job takes the version through `env`, as `verify` already does, so
  no expression text reaches shell source;
- `ci.yml`'s stale note that `Cargo.lock` is ignored is removed, and `ci.yml`
  passes `--locked`.

**Not yet executed by anything:** the workflow's expressions and its
`needs`/`outputs` wiring. `actionlint` is not available here. **The owner's
dry run is the first execution**, and it must pass before the 0.18.0 tag.

## 12. Decisions on PR 3 (2026-11-28)

Accepted:
- the AUR jobs are off until `AUR_PUBLISH` is set, run on the `aur`
  environment, and use the deploy action pinned and read at its SHA, which
  never force-pushes;
- each decision lives in a tested script;
- `omriss-bin` checks that the release serves the bytes CI built before
  anything is pushed;
- §11's items are in.

The dev team's calls:

1. **The rehearsal is accepted:** a dry run with two scratch names, neither
   of them the real ones. The first push to the real packages must not be
   the first push ever.
2. **One approval per AUR job is accepted.** GitHub's review dialog approves
   every waiting job together, so it is one decision for the owner.
3. **The key reaches every package of the owner's AUR account.** That is an
   AUR property; the checklist says so.
4. **Done everywhere: one rule for the whole of CI.** No `${{ }}` in any
   `run:` text, in the Windows job too: the version and the secrets go through
   `env`. `ci.yml`'s actions are pinned to SHAs like `release.yml`'s.
5. **A CHANGELOG line belongs**, under `Added`: the Linux tarball with its
   checksum on each GitHub Release, and the AUR packages `omriss` and
   `omriss-bin`. Markdown only, and the note on the default handler.

**Accepted risk, recorded.** The deploy action trusts `ssh-keyscan` of
`aur.archlinux.org` at run time, and builds its container with `pacman -Syu`
at run time. Pinning the host key would mean forking the action. That is not
worth it for 0.18.0; revisit if the action changes hands.

**PR 4** is items 4 and 5 only.

## 13. PR 4 accepted (2026-11-28)

Every workflow in CI follows two rules, checked by
`scripts/check-workflows.sh` in `ci.yml`'s lint job: no `${{ }}` in `run:`
text, and every `uses:` pinned to a SHA. `windows-build.yml` is included. The
CHANGELOG has its `Added` entry.

Recorded, not done: `ci.yml`'s docs job downloads mdBook with `curl | tar`
and no checksum. That job only builds the docs; it deploys nothing and holds
no secret. It goes with the next change to that job.

**The dev team's part of RFC-072 is complete.**

## 14. AUR publishing withdrawn (owner, 2026-11-30)

The owner: "Publishment on AUR was dropped … We will publish the app on
Flathub." There is no AUR channel, so nothing for the AUR stays in the tree.
Code that publishes nowhere, setup steps for a channel that does not exist,
and a CHANGELOG line promising packages that will never appear would all
mislead.

**Removed:**
- the two AUR jobs and their inputs and outputs in `release.yml`;
- the AUR scripts and their tests, and the `ci.yml` step that runs them;
- `scripts/render-pkgbuild.sh` and `packaging/arch/`;
- the AUR sections, rows and gates of `RELEASE_CHECKLIST.md`;
- every CHANGELOG and docs claim about AUR packages.

**Kept, because 0.18.0 ships them or Flathub needs them:**
- the Linux tarball and its `.sha256`, built by one script;
- the GitHub Release created by CI on the `github-release` environment;
- `packaging/linux/`: the desktop entry, icon and metainfo.

**§4.2 and the Markdown-only decision of §10 carry over to Flathub,** because
a Flatpak installs the same desktop entry. The known-limitations note about
the default handler is reworded to be true of 0.18.0. 0.18.0 installs no
desktop entry itself; the tarball only carries one.

§8's criteria 2 and 3 (AUR) are withdrawn. Criteria 1, 4, 5 and 6 stand. The
two empty packages registered on aur.archlinux.org are the owner's to delete
or orphan.
