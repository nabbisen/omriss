# RFC-074: Flatpak Packaging and Flathub Publishing

**Project:** omriss — Omriss Editor
**Milestone:** M13 — distribution (scheduled after 0.18.0, ROADMAP)
**Status.** Proposed — **since 2026-11-30 the Linux distribution channel** (the owner withdrew AUR publishing; RFC-072 §14). The AUR comparisons below are kept as the record of why this is a separate RFC; no AUR package exists or is planned.
**Document type:** Detailed RFC design
**Primary audience:** Architect, Rust developer, release engineer
**Depends on:** RFC-063, RFC-068, RFC-072
**Related RFCs:** RFC-036, RFC-037, RFC-039, RFC-042, RFC-064

---

## 1. Summary

RFC-072 makes omriss installable on Arch. This RFC makes it installable on
every other desktop Linux: Flathub is the default software source on Fedora
Silverblue, the Steam Deck, elementary OS and Linux Mint, and a first-class one
on Fedora Workstation and Ubuntu.

It specifies the Flatpak manifest, the AppStream metadata Flathub requires, the
sandbox permissions omriss may ask for, the GitHub Actions integration, and —
most importantly — **four properties that must be proven inside a sandbox
before omriss is submitted**, because three of them are invisible to every test
we currently run.

## 2. Why this is a separate RFC from RFC-072

RFC-072 and this RFC share assets and a prerequisite, and differ in everything
else:

| | AUR (RFC-072) | Flathub (this RFC) |
|---|---|---|
| Who builds | the user's machine, or our CI | **Flathub's buildbot** |
| What CI publishes | a `PKGBUILD` push | a manifest push; the build happens elsewhere |
| Runtime libraries | the user's system | a pinned `org.gnome.Platform` |
| Filesystem access | unrestricted | portal-mediated, sandboxed |
| Review | none | human review, days to weeks |

The sandbox is the reason this cannot be a section of RFC-072. It changes what
the *application* must do — not only what packaging must contain — and three of
omriss's existing behaviours meet it (§7, §8).

## 3. What is already satisfied

Flathub's requirements state that **where a portal covers the use case, using
it is mandatory**. For a text editor, that requirement is usually what forces
`--filesystem=home` and the "potentially unsafe" marking on the listing.

omriss already complies, by a default nobody overrode: `rfd` 0.15.4 declares

```toml
default = ["xdg-portal", "async-std"]
```

and `Cargo.toml:31` takes `rfd = "0.15"` with default features. The Linux file
dialog is therefore the XDG Desktop Portal chooser, not a GTK3 dialog — visible
in Task 015's and Task 016's screenshots, which show the portal's "Files"
chooser.

**Consequence:** omriss needs **no static filesystem permission at all**. Every
file it touches is one the user chose through the portal.

## 4. Owner decisions required

### 4.1 The application ID

Flathub IDs are reverse-DNS, must match the MetaInfo `<id>`, and renames are
granted conservatively and not soon after acceptance. It is effectively a
one-way door, and it is needed **before RFC-072 is implemented** (§9).

> **Decided by the project owner on 2026-10-21: `io.github.nabbisen.omriss`.**
> This is a final decision, not a recommendation. RFC-072's asset names were
> amended to match on the same day.

| Option | How it is verified | Listing |
|---|---|---|
| `io.github.nabbisen.omriss` | log in to Flathub's Developer Portal with the GitHub account that **owns** `nabbisen/omriss` | **verified badge** |
| `com.reflerd.omriss` (not chosen) | a token at `https://reflerd.com/.well-known/org.flathub.VerifiedApps.txt`, or a `_flathub.reflerd.com` TXT record | **verified badge** |

`io.github.nabbisen.omriss` satisfies every ID rule: an allowed code-hosting
prefix, exactly four components, no reserved suffix. It is also the ordinary
choice on Flathub for a project whose home is a code host.

**An earlier draft of this section claimed the code-hosting ID could not be
verified. That was wrong.** Flathub's login-provider path verifies an
`io.github.<user>.<app>` ID through the GitHub account that owns the
repository — no domain, no `.well-known` file, no DNS record. Both options
reach the same badge, so the only real difference is what the ID is tied to:
the domain path survives a move off GitHub, the login path does not. Renames
are granted conservatively, so an eventual move would mean living with the old
ID — which many published applications do.

### 4.2 Network access

omriss makes no network request by design. One behaviour contradicts that: the
Markdown preview renders `<img src="https://…">` and the WebView fetches it
(RFC-064 §9a).

| | With `--share=network` | Without |
|---|---|---|
| Remote images in preview | load | **do not load** |
| Tracking pixel in a received document | fetches, revealing IP and open-time | cannot fetch |
| Attack surface | WebView has outbound network | WebView has none |

**Architect's recommendation: do not request network access.** It converts
RFC-064 §9a from a documented risk into an impossibility, and the feature it
costs — remote images in a *local* document preview — is one no user has asked
for.

This is a per-channel behaviour difference, so it must be written down where
users read about behaviour: `PRIVACY.md` §4 currently tells every reader that
preview may fetch remote images. If one channel does not, that section says so
(§8.3).

## 5. The manifest

`packaging/flatpak/io.github.nabbisen.omriss.yaml`, kept upstream in this repository
and copied into the Flathub repository by CI (§10).

### 5.1 Runtime and SDK

`wry` 0.53.5 reaches WebKitGTK through `webkit2gtk-sys` 2.0.1, which declares

```toml
[package.metadata.system-deps.webkit2gtk_4_1]
name = "webkit2gtk-4.1"
version = "2.4"
```

So the runtime must provide the **`webkit2gtk-4.1` pkg-config module** (the
GTK3 / libsoup3 ABI), plus GTK 3 and `libxdo` for `tao`. `org.freedesktop.Platform`
does not ship WebKitGTK; `org.gnome.Platform` does.

Flathub currently offers `org.gnome.Platform` 49, 50 and 51. **Pin the newest
runtime that still provides `webkit2gtk-4.1`, and prove it rather than assume
it** — gate G4 in §7. A runtime that has moved to `webkitgtk-6.0` only would
require either an older runtime (which Flathub does not accept once EOL) or
bundling WebKitGTK (which this RFC rejects, §11).

```yaml
runtime: org.gnome.Platform
runtime-version: '51'          # G4 decides this
sdk: org.gnome.Sdk
sdk-extensions:
  - org.freedesktop.Sdk.Extension.rust-stable
command: omriss
```

### 5.2 Offline build: `Cargo.lock` is a hard prerequisite, again

**Flatpak builds have no network access.** `--share=network` in `build-args` is
explicitly rejected by Flathub. Cargo dependencies are supplied as a generated
source list:

```sh
python3 flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
```

`flatpak-cargo-generator.py` reads **`Cargo.lock`** and nothing else: no
lockfile, no source list, no build. RFC-072 §2 already made the lockfile a hard
prerequisite for AUR, where `cargo fetch --locked` fails without it. Two
distribution channels now fail for the same missing file, by two unrelated
mechanisms. It is no longer a packaging preference; it is a precondition for
Linux distribution of any kind.

Build options follow the generator's documented shape:

```yaml
build-options:
  append-path: /usr/lib/sdk/rust-stable/bin
  env:
    CARGO_HOME: /run/build/omriss/cargo
    CARGO_NET_OFFLINE: 'true'
```

and the build is `cargo build --offline --release -p omriss`.

### 5.3 `finish-args`: the whole list, with a reason each

```yaml
finish-args:
  - --socket=wayland          # show a window
  - --socket=fallback-x11     # show a window where Wayland is absent
  - --share=ipc               # required alongside X11
  - --device=dri              # WebKit rendering; see G1
```

That is the complete set. Specifically **absent**, and each absence is a
decision, not an omission:

| Not requested | Why |
|---|---|
| `--share=network` | §4.2 |
| `--filesystem=…` | §3 — the portal covers every file omriss opens |
| `--talk-name=…` | portals need no static permission; omriss has no tray icon, no D-Bus service of its own |
| `--env=WEBKIT_DISABLE_COMPOSITING_MODE=1` | a workaround for a symptom we have not observed. Add it only if G1 shows it is needed, with the observed symptom named in a comment |

### 5.4 Installed files

```text
/app/bin/omriss
/app/share/applications/io.github.nabbisen.omriss.desktop
/app/share/icons/hicolor/scalable/apps/io.github.nabbisen.omriss.svg
/app/share/metainfo/io.github.nabbisen.omriss.metainfo.xml
/app/share/licenses/io.github.nabbisen.omriss/LICENSE
```

The licence path is a Flathub requirement, and it needs RFC-072 §4.4's
`LICENSE` file to exist — `Cargo.toml` has declared `license = "Apache-2.0"`
since v0.1.0 with no such file in the tree.

## 6. AppStream metadata

Flathub requires a MetaInfo file that passes validation, and requires it to be
**integrated upstream** rather than added in the submission pull request. So it
is repository content, not packaging content: `packaging/linux/io.github.nabbisen.omriss.metainfo.xml`,
installed by the Flatpak manifest. It is already in the tree, and the Linux
tarball carries it (RFC-072 §9.2).

Minimum contents:

- `<id>` identical to the application ID and to the desktop file's basename
- `<name>`, `<summary>`, `<description>` — the summary is a single sentence
  with no marketing and no trailing period
- `<metadata_license>` and `<project_license>Apache-2.0</project_license>`
- `<launchable type="desktop-id">io.github.nabbisen.omriss.desktop</launchable>`
- `<screenshots>` — at least one, at an absolute HTTPS URL, showing the
  application doing its actual job. A screenshot of an empty Welcome screen is
  worse than none
- `<releases>` — one `<release version="…" date="…">` per tag, which CI appends
  (§10.2); the version must match `Cargo.toml`
- `<content_rating type="oars-1.1"/>` — omriss has no user-generated content
  exchange, so every attribute is `none`
- `<developer id="…"><name>…</name></developer>` and `<url>` entries for
  homepage, bugtracker and vcs-browser

Validation is `appstreamcli validate --explain`, run in CI (§10.1) — not left
to a Flathub reviewer to discover.

**This metadata is not Flatpak-specific.** GNOME Software and KDE Discover read
it for natively installed packages too. RFC-072 wrote it once, and both the
tarball and the Flatpak use that one file.

## 7. Five gates that must be proven inside a sandbox

Four of these are invisible to `cargo test --workspace`, because they are
properties of the *environment*, not of the code. None may be assumed.

### G1 — The UI renders at all

`dioxus-desktop` binds `TcpListener::bind((127.0.0.1, 0))` and drives **every**
UI mutation over that loopback WebSocket (`edits.rs:148`). Without
`--share=network`, Flatpak places the app in its own network namespace.

Loopback is expected to exist inside that namespace, which would make the
socket *less* reachable than it is natively — the host cannot connect to it at
all. That is a better answer to RFC-064's trust-boundary problem than the CSP
is, and it costs nothing.

If it is wrong, omriss does not render and the channel is closed. **Prove it
before anything else in this RFC is built.**

### G2 — Saving a file does not corrupt it

`write_atomic` (`file_dialog.rs:100-108`) writes `path.with_extension("tmp.omriss")`
— a **sibling of the target** — then renames over the target.

Inside the sandbox, the target is not `/home/user/notes.md`; it is
`/run/user/1000/doc/<id>/notes.md`, a FUSE directory holding a single document.
Create-sibling-then-rename is the pattern the document portal's FUSE
implementation was rewritten to support, so this is expected to work — but
"expected" is not a standard this project applies to the save path. This is the
source-preservation invariant, under a filesystem we have never tested on.

**Proof required:** run the `round_trip_tests` save path against a
portal-provided path inside the sandbox, and confirm byte equality and that
undo restores the original bytes. A manual save-and-diff is not sufficient.

If G2 fails, the fix is in RFC-068's durable-write design — temp file in the
same directory only when that is possible, write-in-place with `fsync` as the
documented alternative. **It is not `--filesystem=home`** (§11).

### G3 — Opening a file from outside the sandbox

RFC-063 lets omriss take a path argument, and RFC-072 §4.2 registers it as a
MIME handler. A sandboxed application cannot read a path merely handed to it on
its command line.

The desktop entry must therefore use Flatpak's file-forwarding token so the
host path is translated into one the sandbox can reach:

```ini
Exec=omriss @@u %u
```

`%u` rather than RFC-072's `%f`, because forwarding operates on URIs;
`@@u` makes `flatpak run` convert them back to paths before `main` sees them,
so RFC-063's argument handling is unchanged.

**One upstream desktop file cannot serve both channels** — `@@u` is meaningless
to a native install. The Flatpak manifest patches the `Exec` line at build time
with a documented one-line substitution, and §12 asserts the result rather than
trusting it.

**Proof required:** `flatpak run io.github.nabbisen.omriss ~/notes.md` opens the file,
and "Open With" from a file manager does too.

### G4 — The runtime provides `webkit2gtk-4.1`

```sh
flatpak install -y flathub org.gnome.Sdk//51
flatpak run --command=sh --devel org.gnome.Sdk//51 \
  -c 'pkg-config --modversion webkit2gtk-4.1'
```

Pin the newest runtime for which this prints a version ≥ 2.4. Record the
version in the manifest and in this RFC's Status when it is settled.

### G5 — Assistive technology still reaches the UI

Natively, it does. Probed on 2026-10-22 with `gi.repository.Atspi` — the
library Orca itself uses — omriss registers on the a11y bus as `omriss`
[application], toolkit `gtk 3.24.52`, and the WebView's content reaches the
tree with real landmarks, roles and names, including
`[entry] 'Edit section text' editable,focusable`. Evidence:
`.git-exclude/qa/rfc-060-a11y/baseline-tree-20261022.txt`. The systematic
measurement is Task 018, under RFC-060.

**Under the sandbox this is not guaranteed, and the reason is specific to our
stack.** A report from another project on the same stack (wry + WebKitGTK,
2026-10-21) found that accessibility inside a Flatpak needed two conditions,
neither of them a code change:

1. **WebKit's web-process sandbox must be enabled.** It is off by default in
   the GTK3 line — the `webkit2gtk-4.1` ABI we use — and is always on in the
   GTK4 line, which is why GNOME Web does not have this problem.
   `webkit_web_context_set_sandbox_enabled()` is the API, and it is **fatal if
   called after any web process exists**, so the reachable lever is the
   `WEBKIT_FORCE_SANDBOX` environment variable, set in `finish-args`.
2. **The application must present its Flatpak ID.** WebKit's sandboxed process
   reaches portals, and portals expect an application ID; without one, upstream
   reports that saving, printing and notifications break.

**Condition 2 is where omriss has a verified problem.** `tao` 0.34.8 exposes
`EventLoopBuilderExtUnix::with_app_id`, which passes the ID to
`gtk::Application::new`. `dioxus-desktop` 0.7.9 exposes
`Config::with_event_loop`, which would let us supply such an event loop — but
its parameter type is `EventLoop<UserWindowEvent>`, and `UserWindowEvent` lives
in a **private** `mod ipc` with no re-export. The API is therefore unreachable
from a downstream crate.

So if G5 needs the GTK application ID, omriss needs either a direct `glib`
dependency to set the program name early, or an upstream change to
`dioxus-desktop`. **That is lead time**, and the point of recording it here is
that it must be discovered now and not during a Flathub review.

**Proof required:** the accessible tree inside the Flatpak is equivalent to the
native one — same landmarks, same named controls, the editor entry still
`editable,focusable`. Run `scripts/gui/atspi_probe.py` against the sandboxed process.

Note that conditions 1 and 2 come from another project's report, not from our
own observation or from upstream documentation of the *accessibility* effect
specifically. The sandbox API's behaviour and the portal/app-ID requirement are
documented upstream; the link to accessibility is their finding. Treat it as a
strong lead, not as established fact, and let G5 decide it.

## 8. Behaviour that differs under the sandbox

These are not defects, and they must not be discovered by a user.

### 8.1 The recent-files list empties itself

`settings.rs:104-109` filters recent files through `Path::exists()`. A stored
host path does not exist inside the sandbox, so the list does not error — it
**silently becomes empty**, and the user is told nothing.

Under RFC-073 §4.3's typed `OpenFailure` this becomes expressible: a recent
entry that cannot be reached is a `PermissionDenied`, not a non-existent file,
and the two deserve different words. Scheduled there; recorded here because the
sandbox is what makes the distinction visible.

### 8.2 The footer shows a path the user does not recognise

A portal-opened file arrives as `/run/user/1000/doc/ab12cd/notes.md`. Task 015
finding O-4 already noted that the footer shows a full path when opened through
the dialog. Inside the sandbox that path is machine-generated and meaningless.

**Decision:** when the path is under `/run/user/*/doc/`, the footer shows the
file name alone. Owned by whichever RFC next touches the footer; stated here so
it is not rediscovered as a Flatpak defect.

### 8.3 Remote images in preview

Per §4.2, they do not load. `PRIVACY.md` §4 must say which channel it is
describing. A privacy document that overstates what the application does is as
misleading as one that understates it.

## 9. Relationship to RFC-072 — and what must change there

| Asset | Today in RFC-072 | After this RFC |
|---|---|---|
| Desktop entry | `packaging/linux/omriss.desktop` | `packaging/linux/io.github.nabbisen.omriss.desktop` |
| Icon | `packaging/linux/omriss.svg` | `packaging/linux/io.github.nabbisen.omriss.svg` |
| MetaInfo | absent | `packaging/linux/io.github.nabbisen.omriss.metainfo.xml`, installed by both |
| `Exec=` | `omriss %f` | unchanged natively; patched to `omriss @@u %u` in the Flatpak build |
| `LICENSE` | §4.4 adds it | also installed to `/app/share/licenses/$FLATPAK_ID/` |

Flathub requires the desktop file, icon and MetaInfo to be named after the
application ID. Naming them so **upstream** gives one canonical name across
both channels; the alternative — renaming inside the Flatpak build — creates
two names for one file and a rename step that breaks silently when someone
edits the wrong copy.

`Icon=io.github.nabbisen.omriss` resolves correctly for a native install through
`hicolor`, so the same name serves a native install from the tarball.

**RFC-072 is still Proposed, so this is an amendment and not a correction to
shipped work — provided the application ID is decided before RFC-072 is
implemented.** That ordering is the one piece of this RFC that is urgent.

## 10. CI

Flathub **builds on its own infrastructure**, from a `flathub/io.github.nabbisen.omriss`
repository created after review, to which the maintainer gets push access. Our
CI therefore does two different jobs, and neither of them produces the published
artifact.

### 10.1 Validation, on pull requests that touch packaging

```yaml
- uses: flatpak/flatpak-github-actions/flatpak-builder@<pinned-sha>
  with:
    bundle: omriss.flatpak
    manifest-path: packaging/flatpak/io.github.nabbisen.omriss.yaml
    cache-key: flatpak-builder-${{ github.sha }}
```

plus `appstreamcli validate --explain` on the MetaInfo and
`desktop-file-validate` on the desktop entry.

**Trigger on `packaging/**`, `Cargo.lock` and tags — not on every push.** The
job downloads a multi-gigabyte runtime and builds the whole dependency tree;
making every documentation commit wait for it would be a tax on the work this
project actually does.

Its value is specific: a manifest or MetaInfo error is caught by us, in
minutes, instead of by a volunteer reviewer, in days.

### 10.2 Publication, on a release tag

1. Regenerate `cargo-sources.json` from the tagged `Cargo.lock`.
2. Point the manifest's `sources` at the tagged archive from RFC-072 §5.2,
   with its `sha256`.
3. Append a `<release version="X.Y.Z" date="…"/>` to the MetaInfo.
4. Push to `flathub/io.github.nabbisen.omriss`, whose buildbot builds and publishes.

**This job runs only after the release job that verifies tests pass**, exactly
as the Microsoft Store job does. The same rule applies for the same reason:
nothing reaches a user that has not passed the gate.

### 10.3 Security posture

Identical to RFC-072 §5.4 — a dedicated deploy key for the Flathub repository
and nothing else, a protected environment the owner must approve, and every
third-party action pinned to a commit SHA rather than a tag.

**Alternative worth weighing:** Flathub's `flatpak-external-data-checker` can
open the version-bump pull request itself when it sees a new tag, leaving the
merge to the owner. It is slower by one manual step and **stores no credential
of ours anywhere**. For a solo maintainer that trade is defensible; §13 lists
it as an owner decision rather than resolving it here.

## 11. Non-goals

1. **No bundled WebKitGTK.** If no supported runtime provides
   `webkit2gtk-4.1` (G4), that is a reason to reopen this RFC, not to vendor a
   browser engine into our build.
2. **No `--filesystem=host`, `--filesystem=home`, or any static filesystem
   permission** — including as a fallback if G2 fails. A sandbox escape hatch
   added to avoid fixing the write path is the opposite of what this channel is
   for, and it marks the listing as potentially unsafe.
3. **No Snap, AppImage, `.deb` or `.rpm`.** Each is its own channel with its
   own review and its own failure modes.
4. **No beta or nightly Flatpak channel.** Flathub's stable repository is for
   stable software, and new applications must enter it first.
5. **No change to omriss's behaviour outside the sandbox.** Everything here is
   packaging, except the §8 items, which are recorded against their owning RFCs.

## 12. Validation and test plan

- **G1–G5 pass**, each with the command and its output recorded, not a claim.
- `appstreamcli validate --explain` is clean; `desktop-file-validate` is clean.
- The exported desktop entry contains the forwarding token:
  `grep -- '--file-forwarding' ~/.local/share/flatpak/exports/share/applications/io.github.nabbisen.omriss.desktop`
- `flatpak run io.github.nabbisen.omriss` and
  `flatpak run io.github.nabbisen.omriss <path>` both open correctly (G3).
- **The reduced smoke run (checks A–I) is executed against the Flatpak build**,
  not only against a `cargo build --release` binary. Flatpak is a distinct
  platform under RFC-038's rules, and check I in particular must be re-proven:
  a different WebKitGTK build is exactly where escaping behaviour could differ.
- The window's icon and name resolve in the shell's dock — `StartupWMClass`
  matches what `tao` sets.
- `flatpak run --command=sh io.github.nabbisen.omriss -c 'ls /'` shows no host home
  directory.

## 13. Acceptance criteria

1. `io.github.nabbisen.omriss` is accepted on Flathub, installs from a clean
   machine with `flatpak install flathub io.github.nabbisen.omriss`, and is
   **verified** through the GitHub login path (§4.1) — an unverified listing of
   a single-maintainer app gives a user no way to tell it from a repackaging.
2. G1–G5 are proven, with recorded evidence, **before submission**.
3. The sandbox requests no filesystem permission and no network access, or the
   deviation is recorded in this RFC with the owner's decision.
4. `Cargo.lock` is committed (§5.2, RFC-072 §2).
5. A tagged release reaches Flathub without a hand-edited file.
6. `PRIVACY.md` describes preview image loading per channel (§8.3).
7. RFC-072's asset names match the application ID before RFC-072 is implemented
   (§9).
8. The reduced smoke run passes against the Flatpak build.

## 14. Open decisions for the owner

**Resolved:** the application ID — §4.1, decided 2026-10-21.

1. **Network access** — §4.2. Recommendation: no.
2. **Publication mechanism** — §10.3: hold a deploy key and push, or let
   `flatpak-external-data-checker` open a pull request we merge.
3. **Screenshots** — §6 requires at least one hosted at an HTTPS URL. The
   repository has none today; they are also what a prospective user looks at
   first.

## 15. The owner's draft, and the plan to publish (2026-12-19)

The owner drafted a manifest (`.git-exclude/tasks/owner/flathub-draft/io.github.nabbisen.omriss.yml`)
and asked for publication "on 0.18.1 or later". The design is this RFC's. The draft is the starting
point of the manifest, corrected as follows.

### 15.1 What the draft gets right, and what must change

**Right:**
- the application ID;
- the rust-stable extension;
- an offline, locked build from a generated `cargo-sources.json`;
- `CARGO_HOME` under the build directory;
- the source pinned by tag and commit (0.18.1 is `9dc38fd`, verified);
- Wayland with X11 as a fallback, `ipc`, `dri`;
- **no network and no filesystem permission**, as §4.2 and §5.3 recommend. The draft is read as the
  owner's decision on §14.1: **no network**.

**Must change:**
1. **The runtime.** `org.freedesktop.Platform` has no WebKitGTK, so the build fails at
   `webkit2gtk-sys`. It must be `org.gnome.Platform` and `org.gnome.Sdk`, at the newest version that
   provides `webkit2gtk-4.1` (G4).
2. **`libxdo`.** `tao` links it (`Cargo.lock`: `libxdo`, `libxdo-sys`), and the GNOME SDK is not known to
   ship it. G4 also checks for it. If it is absent, the manifest builds it as a module of its own, from a
   pinned source with its checksum.
3. **The comment on `finish-args`** says "iced, wgpu". omriss draws with WebKitGTK; each permission gets
   §5.3's reason.
4. **The icon.** The draft installs `packaging/linux/icons/hicolor/512x512/…`, which does not exist. The
   tree has one 256×256 PNG, `packaging/linux/io.github.nabbisen.omriss.png`. It goes to
   `/app/share/icons/hicolor/256x256/apps/`.
5. **Missing:**
   - the licence at `/app/share/licenses/io.github.nabbisen.omriss/LICENSE` (§5.4);
   - the `Exec=omriss @@u %u` patch (G3);
   - `CARGO_NET_OFFLINE` (§5.2).
6. `cargo-sources.json` is a placeholder. It is generated from the tag's `Cargo.lock` at each release
   (§10.2), never edited by hand.
7. The manifest lives upstream, at `packaging/flatpak/io.github.nabbisen.omriss.yaml` (§5).

### 15.2 Which version goes first: the first tag that passes, not 0.18.1

0.18.1 cannot be published honestly as it is:
- §8's behaviours would be discovered by users:
  - the recent list empties itself without a word;
  - the footer shows a portal path;
  - a remote image does nothing, while `PRIVACY.md` says it may load.
- G1, G2, G3 and G5 have never been run.

So the first Flathub version is **the first tag on which G1–G5 pass in CI and §8 is built**. The target
is 0.19.0, as a new item 12, which **does not hold the 0.19.0 tag**: if a gate fails, Flathub waits for
the next tag that passes. Flathub's own review is an external queue, and no release waits for it (§1).

### 15.3 Rulings on §14

- **§14.1 network: no** (above). In the Flatpak build, RFC-064's "load remote images" control says, in
  words, that this version of omriss cannot load images from the internet. It never waits for nothing.
  `PRIVACY.md` says which channel does what (§8.3).
- **§14.3 screenshots:** made by `scripts/gui/` from a sample document, in English, at 1080×720. They are
  committed under `packaging/linux/screenshots/`, and the MetaInfo links them at the tag, so a listing
  never shows a newer build than the one it installs.
- **§14.2 publication** is decided after the first acceptance. The first submission is a pull request to
  `flathub/flathub`, which only the owner's account can open, unless the owner authorizes the
  architect to open it with `gh`. The package for it (manifest, sources, MetaInfo) is prepared by the dev
  team, so that **the owner's part is one action or none**.

### 15.4 Order: three PRs

| PR | What |
|---|---|
| 1 | The manifest (§15.1), and a CI job `flatpak`: build with `flatpak-builder`, `flatpak-builder-lint` on the manifest and the MetaInfo, `desktop-file-validate`. It runs on `packaging/**`, `Cargo.lock`, tags and by hand (§10.1). G4 recorded here |
| 2 | G1, G2, G3 and G5 proven inside the sandbox, by machine in CI, with the document portal running. §8's three behaviours built, each with a level-2 test, in both languages |
| 3 | The release side (§10.2): `cargo-sources.json` generated from the tag; the screenshots; the MetaInfo's release entry; the submission package in `.git-exclude/release/<version>/flathub/` |

**Nothing is given to the owner to test.** G5 (assistive technology) is AT-SPI read by machine, as RFC-079
PR 1 did.

## 16. PR 1 accepted; corrections; PR 2's decision (2026-12-20)

**Accepted:** `24a7e70`, `e00f48c`. Answers to the report's questions:
- **The manifest, the CI job and its red proof are right.** Exactly the four permissions, libxdo
  pinned by checksum, actions by commit, `contents: read`, and no secrets.
- **The tree as the source in CI, the tag at release:** as §10.2.
- **The linter unpinned:** accepted. The job holds no secret and no write token.
- **`sudo sysctl` on the runner:** accepted. It is the runner's own throwaway VM.

**Corrected: G3's Exec line.**
- `flatpak-run(1)` says arguments between `@@u` and `@@` are passed on **as URIs**. omriss would then
  receive `file:///run/user/…/doc/…` and try to open a file of that name.
- **It is `Exec=omriss @@ %f @@`**, which passes paths, so RFC-063's argument handling is unchanged.
- §7 G3's text (`@@u %u`) is withdrawn. PR 2 proves "Open With" from outside.

**Before PR 3** (an independent review):
- The generator's Python packages are installed from a lock file with hashes (`--require-hashes`), because
  PR 3's `cargo-sources.json` is what Flathub builds from.
- `check-flatpak.sh` compares the built metadata's `[Context]` with exactly the four permissions, so a
  quoted or unexpected permission (`session-bus`, `system-bus`, `device=all`, `pulseaudio`) fails.

**§8.1 decided: an entry that cannot be reached.**
- The man page says forwarded files are exported **non-persistently**. So a file opened with "Open With"
  may not be reachable at the next start, even though it exists.
- When a recent entry under `/run/user/*/doc/` cannot be opened, the message says:
  > omriss can no longer reach this file. If it still exists, open it with Open, and omriss can read it again.
- It is in both languages, and the entry is not dropped.
- PR 2 measures which entries survive a restart (Open's portal, and "Open With"), and records it here.

## 17. PR 2 accepted; G5 holds the submission; PR 3 decided (2026-12-20)

**Accepted:** `5884700`, `c963c5d`, `9106e38` and the sandbox commits, `ab5b56b`.
- G1, G2 and G3 are proven inside the sandbox by machine, on a runner, each with a red proof.
- §8.1–§8.3 are built.
- The hashed generator.
- The metadata check, which refuses a quoted permission.

**The dev team's four measurements, decided:**
1. **`Exec=omriss %f`, as the tree has it.** Flatpak itself rewrites it at install to
   `--file-forwarding … @@ %f @@`, which passes paths. A `@@` written by hand is refused. §7 G3's
   `@@u %u` and §16's `@@ %f @@` are both withdrawn; the `forward` case reads the installed line.
2. **`--env=GIO_USE_PROXY_RESOLVER=dummy` is accepted in `finish-args`**, as §5.3 allows a workaround once a
   gate shows it is needed.
   - The symptom: GIO asks the network portal for a proxy, the portal refuses inside a sandbox with no
     network, and WebKit never draws. Its comment names that, and it has a red proof.
   - It is better than setting the variable from the program: changing the environment of a running
     process is not safe once threads exist.
3. **G5 fails, so the submission to Flathub waits for it.** Inside the sandbox the accessibility tree has
   the window and none of its 30 nodes. That is a screen reader user getting nothing.
   - **omriss is not submitted until G5 holds.** This is the project's accessibility promise, which RFC-079
     and RFC-080 were 0.19.0's work to keep.
   - **PR 2b finds the cause:**
     - First, a **control**: a known accessible GTK 3 Flatpak application (one from Flathub, run in the
       same private session and the same harness). If its tree is empty too, the harness is at fault, not
       omriss; then the session's accessibility bus is set up as a desktop's is (`at-spi-bus-launcher`
       registered on the session bus, which is where Flatpak looks for it).
     - Then, if the control holds and omriss does not: §7 condition 2, the application ID presented to the
       accessibility bus (tao's `with_app_id`).
   - The report lists what was tried and what each showed. The architect decides the fix.
4. **`x11` beside `fallback-x11`** in the built metadata of an older `flatpak-builder` is accepted, only
   beside it.

**Japanese words** (the architect's):
- `error.open.not_reachable`: 「omriss はこのファイルにアクセスできなくなりました。ファイルがまだある場合は、「開く」で選び直すと、また読み込めます。」
- `preview.remote.no_network`: 「このバージョンの omriss は、インターネット上の画像を読み込めません。このプレビューにあるリモート画像 {count} 枚は表示されません。」
- `preview.remote.no_network_one`: the same with 「1 枚」.

The catalog's own spacing is kept: a space around "omriss" and around numbers.

**PR 3 decided:**
- **Three screenshots, in English, Light, 1080×720, at the default text size,** from a sample document in
  the repository with no personal content:
  1. a document in the Writing Area with the Document Map;
  2. the Settings dialog (text size, colors, language);
  3. the Preview.
- They are taken by `scripts/gui/` from the native build: the same pixels as the sandbox's, on a page that
  can be read.
- **`release.yml` may change before the tag**, run only with `dry_run=true`.
- The submission itself is not automated. Opening the pull request to `flathub/flathub` is the owner's
  one action, or the architect's with the owner's authorization, after G5 holds.

## 18. The order of PR 2b and PR 3 (2026-12-21)

The §17 words are accepted. **PR 2b goes first**, because the submission waits on G5 and screenshots of a
build that cannot be submitted wait for nothing. PR 3 follows. Neither holds the 0.19.0 tag.

## 19. Flathub's AI policy changes who does what (2026-12-23)

The Logolig team published on Flathub first and shared what they learned
(`.git-exclude/upstream/logolig/receive/logolig-to-app-teams-flathub-publication-and-update-2026-12-23.md`).
The architect checked the decisive rules at the source on 2026-12-23:
- Flathub's requirements, "Generative AI policy";
- the submission PR template;
- `AGENTS.md` in `flathub/flathub`.

### 19.1 What the policy says

- **Manifests:** "Flathub manifests must not contain AI-generated or AI-assisted content. Disclosure does not
  exempt manifests from this restriction." `AGENTS.md` tells agents: "Do not generate or edit Flathub
  manifests."
- **The submission:** AI tools "must not open or automate Flathub submission pull requests". They must not
  write the PR's commit messages, description, comments or replies. No AI review may be asked for.
- **Disclosure:** any AI-generated code, documentation or packaging in the application must be disclosed,
  naming "the affected parts and approximate extent". Reviewers decide at their discretion and may reject
  a submission because of "the extent or role of generated material".
- **Allowed:** research, discussion and debugging.
- **Updates** to an app's own repository (`flathub/<app id>`): the policy does not say. Logolig treats them
  as human work and has asked Flathub.

### 19.2 What this withdraws

omriss's code, tests, documentation and packaging are largely written by AI agents under the owner's
direction. So:
1. **`packaging/flatpak/io.github.nabbisen.omriss.yaml` cannot go to Flathub.** The dev team wrote it from
   the owner's draft, with the architect's corrections.
2. §15.3 "or the architect's with the owner's authorization" is withdrawn. **Only the owner opens the
   submission, writes its words, and answers its reviewers.**
3. §15.4 PR 3's "submission package" prepared by the dev team is withdrawn.
4. §10.2 step 4 and §10.3 are withdrawn: no push to Flathub from CI, and no deploy key. **No credential for
   Flathub is stored anywhere.**

### 19.3 The design, if omriss goes to Flathub

- **One manifest, the owner's.**
  - The owner writes it by hand. Their own draft is the start.
  - It replaces the file at `packaging/flatpak/io.github.nabbisen.omriss.yaml`.
  - From then on, agents and CI **only read it.** CI builds and lints it, and G1–G5 prove it, so what is
    tested is what ships.
  - When a gate needs a change, the agents say what fails and why (debugging is allowed). The owner makes
    the change.
  - `cargo-sources.json` is not a manifest. It is generated by flatpak-builder-tools' cargo generator,
    pinned with hashes (§16), from the tag's `Cargo.lock`.
- **The submission is the owner's, every word:**
  - a pull request against `new-pr`, titled `Add io.github.nabbisen.omriss`;
  - the template filled in;
  - the AI disclosure by area and extent (Logolig's reviewer questioned a short one);
  - a video of the Flatpak running (`flatpak run`, not the native build);
  - `bot, build` after each push;
  - the collaborator invitation accepted within a week, with two-factor authentication on.
- **Each update:** the owner sets the manifest's `tag` and `commit`, adds the generated `cargo-sources.json`,
  opens the PR to `flathub/io.github.nabbisen.omriss`, and merges after the test build.
  - **CI prepares the evidence, never the edit.** On the release run, and on every dry run, a job builds and
    lints the owner's manifest at the new tag, with the new sources. It publishes those sources, the tag's
    commit, and the result.
  - It never blocks the release (Logolig 1.34.0: the job that the rehearsal skipped was the one that
    failed).
- **What omriss builds anyway**, from Logolig's list, in PR 3:
  - the MetaInfo validated with `appstreamcli validate --strict`;
  - the screenshot URLs pinned to the tag, not `main`, which `<image>` points at today. This was already
    §15.3;
  - `aarch64` proven by a build, or `flathub.json` with `only-arches`. Flathub builds both by default.

### 19.4 For the owner to decide

Flathub under these terms, or not Flathub for now. Either way PR 2b (G5) goes on, because an AT-SPI tree
that is empty in the sandbox is a fact about omriss to be explained.

## 20. The owner's decision: Flathub, on §19's terms (2026-12-23)

**The owner accepted §19.3.** Each part was checked against the owner's principles: clean, safe and
secure, robust, sophisticated, and a UI that never misleads. Three parts are made sharper here.

| Part | Why it holds | Made sharper |
|---|---|---|
| One manifest, the owner's; agents and CI only read it | **Clean:** one file, so what CI proves is what Flathub builds. **Safe:** Flathub's rule is kept, not argued | **1** |
| The submission in the owner's own words, with a full disclosure | **Never misleads:** the AI-written parts are named, including the MetaInfo and desktop file, which the manifest installs from the tag | — |
| Each update by the owner's hand, from CI's evidence | **Secure:** no Flathub credential exists to leak. **Robust:** the job runs on every dry run too, and never blocks the other channels, because Flathub's queue is external (§1) | — |
| Screenshot URLs pinned to the tag | **Never misleads:** a listing never shows a newer interface than the one it installs | **2** |
| `appstreamcli validate --strict` | **Robust:** our CI does not run it today. It passes locally on 2026-12-23 | — |
| `aarch64` proven, or not offered | **Never misleads** | **3** |

### 20.1 Made sharper

1. **The owner writes the manifest from their own draft** and the reasons in §15–§17, **not by copying
   lines** from the current file. Copied lines would be AI-assisted content, and the disclosure "none" for
   the manifest would then be untrue.
   - The current file stays only until the owner's replaces it, as the vehicle for PR 2b's investigation.
   - The architect commits the owner's file **byte for byte as handed over**, with the trailer
     `Manifest-by: owner`.
   - `check-flatpak.sh` fails when the newest commit touching the manifest lacks that trailer. An agent's
     edit by accident is then caught by construction, not by a promise.
2. **The pin is set in each release's tag commit,** from 0.19.0:
   `https://raw.githubusercontent.com/nabbisen/omriss/<tag>/docs/assets/…`. The tag points at the commit
   that names it, so the picture is that release's.
   - `release.yml`'s `verify` refuses a MetaInfo `<image>` that does not name the tag being released, or
     whose file is not in the tag's tree.
   - A dry run of a branch reports this as a notice, like the `<release>` entry.
3. **`x86_64` only (`flathub.json`, `only-arches`), unless G1–G5 pass on an `aarch64` runner.** A package that
   only builds there is not enough. Dropping an architecture later strands its users on the last
   version (Flathub's maintenance guide), so it is not offered until it is proven. `flathub.json` is part
   of the submission, so the owner writes it.

### 20.2 Order

1. **PR 2b:** G5's cause, with the control first (§17). The dev team may change the current manifest to
   test a cause. The fix is reported in words, for the owner's manifest.
2. **The owner writes the manifest** (`.git-exclude/tasks/owner/flathub-manifest.md`). CI's G1–G5 then run
   on it.
3. **PR 3**, as §17 decided, with §19.3 and §20.1:
   - the evidence job, on the release and on dry runs;
   - `--strict`;
   - the pin check;
   - the trailer check;
   - the `aarch64` measurement;
   - the three screenshots.
4. **The owner submits**, once G1–G5 hold on the owner's manifest.

## 21. G5's cause found; the fix decided (2026-12-23)

**Accepted:** `850a614` and `32dbb8f`. They are measurement scripts, and each run is compared with its
expectation. The report is `.git-exclude/review-request/074-pr2b/README.md`. It has 15 rows, with two
controls first.

### 21.1 The cause

- **Not the harness:** Mousepad (GTK 3) and Epiphany (WebKitGTK 6) show full trees in the same session.
- **Not omriss's code:** a bare GTK 3 + WebKitGTK 4.1 window shows the same empty tree inside the sandbox.
- **What happens:** WebKitGTK 4.1 starts its web process inside the application's own sandbox, unless the
  program opts in to WebKit's sandbox. That process asks the accessibility bus for a name, and Flatpak's
  proxy refuses it. The page never joins the tree.
- **Why a manifest can't grant it:** `--a11y-own-name` grants the name only on the command line. In
  `finish-args` it is written to the metadata and not turned into a rule (Flatpak 1.16 and 1.18,
  measured).

### 21.2 The fix: both parts, nothing else

1. **The manifest: `--env=WEBKIT_FORCE_SANDBOX=1`.**
   - WebKit then starts its web process through Flatpak's portal, in a sandbox of its own. That is
     WebKit's design for a Flatpak, and what WebKitGTK 6 always does.
   - **No new permission is needed.**
   - **It is stricter, not looser:** web content no longer runs with even the application's four
     permissions.
   - Its reason goes in a comment, like `GIO_USE_PROXY_RESOLVER`'s. It is a WebKit variable, so a runtime
     update could change it. G5 then turns red, which guards it by construction.
2. **The code: the application's ID, on Linux.**
   - Before the event loop is built, `main` creates a `gio::Application` with the ID
     `io.github.nabbisen.omriss` and `ApplicationFlags::NON_UNIQUE`, and makes it the default. WebKit
     names its sandbox from the default application's ID, and the portal accepts only the Flatpak ID.
     Without it, the web process aborts (row 11).
   - **Through `gio`'s safe API.** `gio` 0.18 is already in the lock file through `tao`, so there is no
     new crate, no `unsafe` and no `extern`. The dependency is Linux-only.
   - **It lives as long as the process.** `g_application_set_default` takes no reference, so `main` keeps
     the object alive across the launch.
   - **It is never registered.** It does not touch D-Bus, and nothing makes the process unique.
   - **Linux always, not only in the Flatpak:** the application has one identity everywhere, and the same
     code runs on both paths. The native GUI suite proves it.

### 21.3 Refused

- **tao's `with_app_id`:** it makes the application unique. A second launch then passes its file to the
  first instance, which **panics and loses an unsaved document**, as measured.
- **`g_set_prgname`:** it changes the window's class and the accessible name, and it was not run with the
  sandbox.
- **`--a11y-own-name`:** see §21.1.

### 21.4 §5 in words

Inside the Flatpak, the page is drawn by a web process that WebKit starts in a **sandbox within the
sandbox**, through the Flatpak portal. On Windows, macOS and native Linux nothing changes: the variable is
the manifest's alone.

### 21.5 The owner's manifest

It carries the same line, written by the owner from §21.2.1's words. Until the owner's manifest replaces
the current one, the current one carries it too. It is not submitted, and CI then proves G5 on `main` now.

## 22. PR 2c accepted: G5 holds (2026-12-23)

**Accepted:** `2430122`.

**G5 holds in CI:** the sandbox's tree has the native tree's 30 nodes. **G1–G5 all hold**, so Flathub now
waits only for the owner's manifest.

**The proof:**
- Each half is red without the other:
  - with the variable but not the code, every case fails, because the web process aborts;
  - with the code but not the variable, G5 fails.
- `regress-second-launch.sh` fails on the refused `with_app_id`, naming the panic. On this build it
  passes: a second launch leaves the first window, its tree and its unsaved text intact, and the text
  then saves.
- Five mutants of `identity.rs` are caught. One, `set_default` removed, was missed at first, because GLib
  makes a process's first application its default. The test now creates one first, as `tao` would.

**What lands now, and when:**
- **PR 3 starts now**, as §20.2 describes, except the trailer check. That check comes in **PR 3b, which
  lands in the same push as the owner's manifest**: the current manifest has no trailer, so the check
  would be red on it.
- **The pin check is in PR 3.** If PR 3 lands before 0.19.0's tag, it checks 0.19.0's tag commit too.

## 23. PR 3 accepted; aarch64 offered; G5 on Flatpak 1.14 is a question (2026-12-23)

**Accepted:** `727c802`.
- **The MetaInfo check:** `appstreamcli --strict`, and three screenshots in `docs/assets`.
- **The pin check** in `verify`: notices on a branch's dry run, a refusal in a real run.
- **The evidence job:**
  - it never blocks, which a dry run proved: it failed and the run stayed green;
  - it holds no credential;
  - it runs with `contents: read`;
  - its actions are pinned by commit.
- **The online lint stays.** Flathub runs it. A branch that adds a screenshot is red on `flatpak.yml` until
  the file is on `main`, and that is accepted.
- **The architect reads `flathub-evidence`'s `result.md`** on every release and dry run, because a failed
  job there leaves the run green (`RELEASE_CHECKLIST.md`, "The Flathub evidence").

### 23.1 Screenshot 02 is taken again

Its last line is cut at the window's edge, mid-sentence. A store picture that cuts a sentence looks like a
fault, and it is the first thing a new user sees.
- The dialog does not fit at 1080×720, and its scrollbar says so. So the picture is taken with the dialog
  scrolled so that **no line is cut at any edge**.
- The edge falls between two groups, and the dialog's heading stays in view if it can.
- The focus ring stays: it is true.

### 23.2 aarch64: offered, and proven at every release

G1–G5 hold on `ubuntu-26.04-arm` with Flatpak 1.16.6, as on x86_64. **So Flathub builds both, its default,
and no `flathub.json` is needed. The owner writes nothing for it.**

Proof that is a week old does not stand for a release. So **`flatpak.yml` runs on both architectures for a
tag** (`ubuntu-latest` and `ubuntu-26.04-arm`), and on x86_64 alone for a change to `packaging/**` and the
rest. No arm job runs on every push.

### 23.3 G5 fails on Flatpak 1.14.6, on both architectures

Flatpak 1.14.6 fails G5 on Ubuntu 24.04, on x86_64 as well. That is not the architecture; it is the Flatpak
version. **Ubuntu 24.04 LTS ships Flatpak 1.14.** A screen reader user there would get an empty window, with
nothing to tell them why. That is the failure this RFC exists to prevent.

**It holds the submission, as G5 did, until it is decided.** The owner's manifest is not written yet, so
this costs nothing now.

**PR 3c measures, on 1.14.6:**
1. the proxy's log, with and without `WEBKIT_FORCE_SANDBOX=1`;
2. what the portal's `Spawn` gets for the web process, and whether 1.14's portal has the accessibility
   name option at all;
3. whether any remedy holds on both 1.14 and 1.16, without a permission;
4. the Flatpak versions shipped by Ubuntu 24.04 and 26.04, Debian 12 and 13, and current Fedora.

Then the architect decides, from these:
- a remedy for both versions;
- `--require-version`, which refuses to install where the tree would be empty, while the tarball still
  serves those users;
- or words that say so where a screen reader user will hear them.

## 24. PR 3c accepted; Flatpak 1.16 or later is required (2026-12-23)

**Accepted:** `8c8f774`.
- **Screenshot 02 was looked at:** no line is cut at either edge, and the caption says what the picture
  shows.
- **The two-architecture plan** is held by CI's lint, with 11 mutations caught. Its first tag run is the
  one proof left; `RELEASE_CHECKLIST.md` has the item.
- **The measurements.**

### 24.1 The facts

- **Flatpak 1.14 cannot grant the web process its accessibility name in any way.** Its portal (API 6) has no
  `sandbox-a11y-own-names`. `flatpak run` has no `--a11y-own-name`. WebKit sends the option anyway, and 1.14
  ignores it.
- Flatpak's NEWS says both arrived in **1.15.11**, so **1.16.0 is the first stable release that has them**.
  The measurements are 1.14.6 (fails) and 1.16.6 (holds); 1.16.0 to 1.16.5 were not run.
- **No remedy holds on both versions.** The grant is Flatpak's to give, and the application cannot give it to
  itself.
- **Ubuntu 24.04 LTS is the only distribution read that ships Flatpak below 1.16** (1.14.6). Debian 12's
  security suite carries 1.16.6.

### 24.2 Decided: `--require-version=1.16.0`

Of §23.3's three ways:
- **Words alone are refused.** They would ship a window known to be empty to a screen reader user, and
  explain it afterward. That is a promise broken first and apologized for second.
- **`--require-version` keeps every promise.**
  - Where omriss installs, its page reaches a screen reader.
  - Where it cannot, Flatpak refuses before anything is installed and says why ("needs a later flatpak
    version", measured on 1.14.6).
  - Nothing is left half-working, and the line is Flatpak's own mechanism for this.
  - Those users keep the Linux download.
- **1.16.0, not 1.16.6:** the requirement follows the version that has the feature, by Flatpak's own record.
  It does not raise the floor for bug fixes we have not seen.

**And words beside it:** the installation documentation says the Flatpak needs Flatpak 1.16 or later, and
that on Ubuntu 24.04 the Linux download from the GitHub Release is the way. Someone who meets the refusal
then finds the answer.

**The cost, said plainly:** an Ubuntu 24.04 user whose Flatpak is 1.14 cannot install omriss from Flathub. A
newer Flatpak or the download serves them.

### 24.3 What changes

- **In the current manifest** (§21.5: it carries what the owner's will carry, so CI proves it on `main` now):
  `--require-version=1.16.0`, with its reason in a comment.
- **`check-flatpak.sh`** pins it:
  - the line in `finish-args`, exactly;
  - `required-flatpak=1.16.0` in the built metadata's `[Application]`;
  - a self-test case for each, missing or with another value.
- **The owner's manifest** carries the same line, written by the owner from these words.
- **The documentation** as above, in English and Japanese.

**With this, §23.3 no longer holds the submission.** It waits only for the owner's manifest.

## 25. PR 3d accepted (2026-12-24)

**Accepted:** `235fe8a`, `22adebf` and `f04a969`.
- **`--require-version=1.16.0`** is in the current manifest, with its reason.
- **`check-flatpak.sh` pins it twice:** the `finish-args` line and `required-flatpak=1.16.0` in the built
  metadata. Lowered, raised, missing, or doubled, each is refused.
- **The red proofs:**
  - the line removed fails CI, at both pins;
  - on Ubuntu 24.04 (Flatpak 1.14.6) the install is refused, with "needs a later flatpak version";
  - on 26.04 (1.16.6) G5 holds.
- **The documentation:** `README.md`, "Installing on Linux", in English and Japanese, and `PLATFORMS.md`. The
  architect changed three things in the Japanese:
  - 「Flatpak（Flathub）版は準備中で、まだ公開していません」;
  - 「そこではインストールできないようにしています」, in place of 「お断りします」;
  - 「お使いのバージョン」, as the catalog says it.
- **No CHANGELOG line.** Nothing reaches a user until the Flatpak is published, and its first release note
  says it.

**Everything of RFC-074 that agents can do is done.** The submission waits for one thing: **the owner's
manifest** (`.git-exclude/tasks/owner/flathub-manifest.md`). PR 3b, the trailer check, lands in the same
push as that manifest.

## 26. The generator's download retried (2026-12-26; does not hold a tag)

`scripts/flatpak-sources.sh` fetches the pinned `flatpak-cargo-generator.py`
from raw.githubusercontent.com with one `curl -fsSL`. It got HTTP 503
three times on 2026-12-26: Flatpak on `f9c828d`, and two dry runs'
`flathub-evidence`. The same URL answered 200 from outside each time.

The bytes are checked against the pinned SHA-256 before anything runs, so
a retry cannot let other bytes through. Decided:
- `curl --proto =https --retry 5 --retry-all-errors --retry-delay 10`, with
  the checksum check unchanged;
- a test that requires the retry flags, with its mutation.

The Flathub manifest, `flathub.json` and submission text are not touched
(§19).

### 26.1 PR 3e accepted (2026-12-26)

`8b1d86e` (review 143). The generator's `curl` retries five times, ten
seconds apart, over https only. The SHA-256 check that follows is
unchanged. `check-flatpak.sh` requires all of this, and its self-test
removes each flag in turn.
