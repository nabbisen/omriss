# Platform Support

omriss targets three desktop platforms. This document defines the support
matrix, known constraints, and the policy for adding new platform-specific
behavior.

---

## Supported Platforms

| Platform | Status | Runtime | Notes |
|----------|--------|---------|-------|
| Linux (X11) | Supported | WebKitGTK via Dioxus/wry | Install system packages first |
| Linux (Wayland) | Supported (via XWayland) | WebKitGTK | Native Wayland support follows wry upstream |
| macOS | Supported | WKWebView | No extra packages required |
| Windows | Supported | WebView2 | Requires WebView2 runtime (bundled in recent Windows) |

---

## Linux: the download, and the Flatpak

The Linux download (a tarball on each GitHub Release) needs the system packages below. **The Flatpak, when it is published, needs
Flatpak 1.16 or later** (its manifest says `--require-version=1.16.0`): older Flatpaks cannot give the web process its
accessibility name, so Flatpak refuses to install it there rather than install a window that a screen reader cannot read.
**Ubuntu 24.04 LTS ships Flatpak 1.14**: use the download there. The reasons and both languages are in the README,
"Installing on Linux".

## Linux System Packages

**These packages must be installed before running `cargo build` or `cargo run`.**
If they are missing, the build will fail with a `webkit2gtk-4.1 was not found`
error from pkg-config.

**Debian / Ubuntu (22.04+):**

```sh
sudo apt install libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev \
                 libgtk-3-dev libxdo-dev libssl-dev
```

**Fedora / RHEL:**

```sh
sudo dnf install webkit2gtk4.1-devel javascriptcoregtk4.1-devel \
                 gtk3-devel openssl-devel
```

**Arch Linux:**

```sh
sudo pacman -S webkit2gtk-4.1 gtk3 openssl xdotool
```

### Troubleshooting: "PKG_CONFIG_PATH is not set"

If the packages are installed but the build still fails with
`Package 'webkit2gtk-4.1' not found`, pkg-config cannot find the `.pc` files.
Find and expose them manually:

```sh
# Locate the .pc file
find /usr -name 'webkit2gtk-4.1.pc' 2>/dev/null

# Export its directory and retry
export PKG_CONFIG_PATH=/usr/lib/x86_64-linux-gnu/pkgconfig   # adjust path as found
cargo run -p omriss
```

On Debian/Ubuntu the `.pc` files are usually at
`/usr/lib/x86_64-linux-gnu/pkgconfig/`. On Fedora they are under
`/usr/lib64/pkgconfig/`.

---

## Platform-Specific Behavior

### Keyboard Modifiers

On macOS the Cmd key is used where Linux/Windows use Ctrl. The keyboard
handler in `crates/app/src/input/keyboard.rs` normalises this automatically
using the `keyboard-types` crate's modifier detection.

### File Dialogs

Native file dialogs (`rfd` crate) use the platform's standard picker:

- Linux: the desktop's file-chooser portal (`xdg-desktop-portal`, whichever backend the desktop provides); if the
  portal cannot be reached, `zenity`, if it is installed (`rfd` 0.18, which no longer uses GTK itself)
- macOS: NSOpenPanel / NSSavePanel
- Windows: IFileOpenDialog / IFileSaveDialog

If there is no portal and no `zenity` (a headless or minimal Linux system), the dialog cannot open, and
`rfd` 0.18 returns "no file", exactly as when you cancel. omriss tells them apart by time: a "no file" in under
300 ms (the failure takes a few milliseconds; a person needs a window drawn, seen and dismissed) means the dialog never
opened, and the status line says so, and for Save As that nothing was saved (RFC-089 §9.8). A failure slower than that
still looks like a cancel (see the known limitations).

### Config Directory

Settings are stored in platform-appropriate locations (RFC-036):

| Platform | Path |
|----------|------|
| Linux | `~/.config/omriss/settings.toml` |
| macOS | `~/Library/Application Support/omriss/settings.toml` |
| Windows | `%APPDATA%\omriss\settings.toml` |

---

## Policy for Platform-Specific Code

All platform-specific behavior must be isolated in the `omriss` app package.
`omriss-core`, `omriss-ui` and `omriss-components` must compile and test on any
host without GUI libraries (RFC-001, RFC-010 boundary rule, RFC-075).
`omriss-components` is held to a stricter check: it must also build for
`wasm32-unknown-unknown`, which fails if a platform dependency creeps in.

Platform-specific workarounds should be documented inline with a reference
to the upstream issue where applicable.

---

## Release Platform Matrix

A release may only claim support for a platform that has passed the smoke
test checklist in `RELEASE_CHECKLIST.md`. Platforms tested and passing are
listed in the release notes under "Platform Notes".

---

## Known Constraints

- No mobile (iOS/Android) support.
- No browser/web app distribution.
- No ARM/RISC-V testing in initial releases (community contributions welcome).
- Wayland: some compositor-specific window management edge cases may apply.
  Report issues with your compositor name and version.
- Unsigned macOS builds will show a Gatekeeper warning. See
  `RELEASE_CHECKLIST.md` for verification instructions.
