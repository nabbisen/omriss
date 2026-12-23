# omriss

[![crates.io](https://img.shields.io/crates/v/omriss-core?label=rust)](https://crates.io/crates/omriss-core)
[![Rust Documentation](https://docs.rs/omriss-core/badge.svg?version=latest)](https://docs.rs/omriss-core)
[![Dependency Status](https://deps.rs/crate/omriss-core/latest/status.svg)](https://deps.rs/crate/omriss-core)
[![License](https://img.shields.io/github/license/nabbisen/omriss)](LICENSE)

**Omriss Editor** — a next-generation text editor that helps you clarify ideas
and refine them, consideration by consideration, **layer by layer**.

omriss treats a Markdown document as a stack of layers: the Document Map is
the map, and each section is a layer you can focus on in isolation. You
open one section, refine just that thought, and come back up a level — without
the rest of the document getting in the way, and without the editor ever
rewriting a byte you didn't touch.

Markdown is where omriss starts: it is growing into a local-first **structured
plain-text editor**, extending the same layer-by-layer model to other
plain-text formats such as JSON and TOML. See
[File Formats](docs/src/file-formats.md) for what is supported today.

![screenshot-01](docs/assets/screenshot-01.png)

## Design principles

1. **The raw Markdown text is the canonical document.** The outline tree is a
   derived index, rebuilt after every committed edit. Saving always writes the
   canonical text back verbatim — never a serialization of an AST.
2. **Editing one section never rewrites unrelated source bytes.** Replacing a
   section body splices exactly that byte range; every byte outside it is
   preserved bit-for-bit (whitespace quirks, HTML comments, code fences,
   CRLF line endings, missing trailing newlines — all of it).
3. **Conflicts are impossible by construction.** Every edit carries the
   document revision it was composed against; stale edits are rejected before
   any mutation (optimistic concurrency, RFC-002/RFC-008).
4. **Undo/redo are first-class, byte-exact mutations** with bounded history
   (RFC-044).
5. **The GUI speaks your language.** UI strings are catalog-based with
   English fallback; English and Japanese ship in the MVP (RFC-043).

## Workspace layout

| Crate | Role |
| --- | --- |
| `crates/core` (`omriss-core`) | Document engine: canonical text, outline index over `pulldown-cmark`, section-body edits, undo/redo. No GUI dependencies. |
| `crates/ui` (`omriss-ui`) | Renderer-independent GUI logic: editor session, focus navigation with back/forward history, i18n catalogs. |
| `crates/components` (`omriss-components`) | Dioxus components built on `omriss-ui`: the panes, dialogs and toolbar. No platform code, so it also builds for `wasm32-unknown-unknown`. Not published. |
| `crates/app` (`omriss`) | The desktop host: window and system WebView, file dialogs via `rfd`, settings, and the wiring that connects the components to the session. |

Design documents live in [`rfcs/`](rfcs/) (see the
[RFC index](rfcs/README.md) and the lifecycle policy in
[`rfcs/done/000-rfc-lifecycle-policy.md`](rfcs/done/000-rfc-lifecycle-policy.md)).
The user guide sources live in [`docs/`](docs/) as an mdBook.

## Building

Requires Rust 1.88+ (edition 2024). Core, UI logic and the components build everywhere:

```sh
cargo build            # builds omriss-core, omriss-ui and omriss-components (default members)
cargo test             # runs the full unit + golden integration suite
```

### Desktop GUI

The `omriss` app package links the platform WebView, so it is excluded from the
default members. On Linux (Debian/Ubuntu) install the native packages first:

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev
cargo run -p omriss
```

Windows (WebView2) and macOS (WKWebView) need no extra packages:

```sh
cargo run -p omriss
```

Open a file straight from the command line: `cargo run -p omriss -- notes.md`.

## Using omriss

* The left Document Map lists and organizes sections of the open document.
* Click a section to **focus** it: you see its breadcrumb path, its text in
  the Writing Area, and its direct subsections as navigation links.
* Edit the body; valid drafts apply before navigation, preview, search, or
  save. Only that section's bytes change.
* **Back / Forward** retrace your focus history like a browser.
* **Undo / Redo** restore the document text byte-exactly.
* Use header **Search** to find text, and header **Settings** to switch the GUI
  language (English / 日本語).

## Platform Support

omriss runs on Linux, macOS, and Windows. See [PLATFORMS.md](PLATFORMS.md)
for the support matrix, required system packages, and known platform
constraints.

> **Unsigned builds:** Early releases are not code-signed. On macOS, use
> Right-click → Open to bypass Gatekeeper. The Linux tarball on each GitHub
> release is published with its SHA-256 checksum (`…tar.gz.sha256`); check it with
> `sha256sum -c omriss-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz.sha256` in the
> folder you downloaded both files to.

### Installing on Linux / Linux へのインストール

**English**

- **The Linux download** is a tarball on each GitHub Release, with its `.sha256`. It runs on any distribution that has the
  system packages listed in [PLATFORMS.md](PLATFORMS.md).
- **The Flatpak (Flathub) is planned and not published yet. It needs Flatpak 1.16 or later.** In the Flatpak's sandbox the
  page is drawn by a web process, and a screen reader reaches that process only through a feature that Flatpak added
  in 1.16. On an older Flatpak the window would look right and be empty to a screen reader, so the package refuses to
  install there: Flatpak says *needs a later flatpak version*, and nothing is installed.
- **Ubuntu 24.04 LTS ships Flatpak 1.14**, so omriss cannot be installed there from the system's Flatpak. Use the Linux
  download, or a newer Flatpak. `flatpak --version` shows yours.

**日本語**

- **Linux 用ダウンロード**は、GitHub の各リリースにある tar.gz（`.sha256` 付き）です。[PLATFORMS.md](PLATFORMS.md) に挙げた
  システムパッケージが入っているディストリビューションなら、どれでも使えます。
- **Flatpak（Flathub）版は準備中で、まだ公開していません。Flatpak 1.16 以降が必要です。** Flatpak のサンドボックスの中では、
  画面は Web プロセスが描画し、スクリーンリーダーがそのプロセスに届くのは、Flatpak 1.16 で加わった仕組みを通したときだけです。
  それより古い Flatpak では、見た目は正しくてもスクリーンリーダーには空のウィンドウになってしまうため、そこではインストール
  できないようにしています。Flatpak は *needs a later flatpak version* と表示し、何もインストールされません。
- **Ubuntu 24.04 LTS の Flatpak は 1.14 です**。このため、システムの Flatpak では omriss をインストールできません。
  Linux 用ダウンロードを使うか、より新しい Flatpak を入れてください。お使いのバージョンは `flatpak --version` で分かります。

## Documentation

```sh
cargo install mdbook
mdbook serve docs
```

Full docs cover working in layers, structural editing, keyboard reference,
known limitations, and the architecture.

## Release Policy

Public releases require explicit sign-off from the product owner. See
[RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md) for the full checklist
including data-integrity tests, platform smoke tests, and the required
sign-off form.

## License

Apache-2.0 — see [LICENSE](LICENSE). Copyright (c) nabbisen.
