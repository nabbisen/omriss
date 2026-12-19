# Security Policy

## Reporting a Vulnerability

**Please do not open a public issue for a security problem.**

Report privately through GitHub's [private vulnerability
reporting](https://github.com/nabbisen/omriss/security/advisories/new) for this
repository. That channel is monitored and lets us discuss a fix before any
detail becomes public.

Please include what you have: the version or commit, the platform, what an
attacker gains, and the smallest input or steps that show it. A file that
reproduces the problem is worth more than a description of one.

You should get an acknowledgement within a week. omriss is maintained by one
person, so a fix may take longer than an acknowledgement — you will be told
which is happening.

## Supported Versions

Only the latest release receives security fixes. omriss is pre-1.0 and moves
forward rather than backporting.

## Threat Model

omriss is a local desktop editor. It makes no network requests, has no server
component, no plugin system, no telemetry, and no account. It reads and writes
files you point it at.

That leaves one thing genuinely worth attacking: **omriss opens files other
people wrote.** Markdown and JSON are exchange formats — a shared note, a
README, a downloaded template, a repository you cloned. A document is untrusted
input, and anything a document can make the application do is in scope.

In scope:

- a document causing code execution, or reading or exfiltrating other data,
  when opened, previewed, or edited;
- a document causing omriss to write outside the file being edited;
- **loss or silent corruption of a user's file** — the guarantee the product
  exists to make, and we treat a preservation failure as a security issue even
  though no attacker is involved;
- a crash reachable from document content or from a file path.

Out of scope:

- anything requiring an attacker who already has code execution as your user;
- unsigned builds triggering SmartScreen or Gatekeeper warnings — this is
  documented in `RELEASE_CHECKLIST.md`, not a vulnerability;
- vulnerabilities in the platform WebView (WebKitGTK, WKWebView, WebView2)
  itself; report those upstream, though please still tell us if omriss's use of
  the WebView makes one reachable.

## The settings file

omriss's settings file (`settings.toml`, in the user's config folder) holds **the full paths of the
recently opened files, in plain text**, by design: the list is shown on the Welcome screen. It never holds
document content (RFC-036). A settings file that omriss cannot read is moved aside to `settings.toml.bak`
and is **not deleted**, so that copy holds the same paths; the notice names it. Anyone who can read the
user's config folder can read both.

**The user can stop the list being kept.** In Settings, *Recent files*, "Remember recently opened files"
turns it off. Turning it off also clears the list (omriss asks first and says how many files it will
forget), and while it is off omriss records no path and the list in the file is empty: the file says `recent_files = []`.
"Clear the list" empties it and keeps remembering. Clearing empties the list **in the settings file**;
copies of that file that omriss set aside earlier as `settings.toml.bak` are not touched and still hold
the old paths, so those are to be deleted by hand (the notice that set one aside names it). The files
themselves are never touched by any of this.

## Dependencies and licences

**The dependencies and their licences are checked with `cargo-audit` and `cargo-deny`.**
`.github/workflows/dependencies.yml` runs both, at pinned versions, on every push to `main`,
on every pull request, and **once a week**, so an advisory published about a crate that has not
changed is seen in a quiet week too. The rules are in `deny.toml`:

- **A known vulnerability, or a yanked crate, fails the check.**
- **"Unsound" and "unmaintained" warnings fail it too, unless `deny.toml` ignores the
  advisory with its reason:** why the affected code is not reachable from omriss, or why
  nothing maintained can replace it yet, and what would. An ignore without a reason is not
  accepted. `scripts/audit.sh` gives `cargo audit` the same ignores, read from `deny.toml`, so
  the two tools cannot disagree.
- **An advisory in the tree is handled by an update or by a reasoned ignore, never by silence.**
  A new advisory turns the next run red; that is intended. An advisory in a dependency is not by
  itself a vulnerability in omriss, because reachability matters. If you can show a path from
  omriss's own code to one, that is very much worth reporting.
- **Sources:** crates.io only. The one patched crate omriss carries (the Dioxus interpreter,
  `vendor/`) is checked against the registry's copy by `scripts/check-vendored.sh`.

**Licences.** omriss is Apache-2.0. The Rust crates it is built from may be permissively
licensed (MIT, Apache-2.0, BSD, ISC, Zlib, and the like) or MPL-2.0, which is file-scoped and
does not reach omriss's own files. **GPL, LGPL and AGPL, in any version, are never allowed,** and
`scripts/check-deny-policy.sh` fails the build if one is added to the allow list. A crate offered
under a choice of licences passes when one allowed alternative exists. Any other licence waits
for the maintainers' decision.

**What this does not cover.** The policy governs the Rust crates omriss is built from. It does
not govern the platform's own libraries, which omriss links at run time and does not ship: on
Linux the system WebView (WebKitGTK) and GTK are LGPL-2.1-or-later, and omriss cannot use a
WebView there without them (they are your system's libraries, or the Flatpak runtime's). "No
LGPL" is a statement about the crates, not about them.

**Third-party notices.** [`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md) holds the licence
texts of the crates omriss is built from, on Linux, Windows and macOS, and of the Rust standard
library. It is generated from
`Cargo.lock` by `cargo-about`, CI fails when it is not current, and the Linux tarball and the
Windows package carry it beside omriss's own `LICENSE` and the standard library's own list of
notices, `COPYRIGHT-library.html`, as the Rust toolchain that built them ships it. Crates that ship no licence file of
their own are listed with the permission text of the licence they declare. What the standard
library is built from and Rust's list does not name is quoted in the file's section for the
standard library; CI compares the library's source (`rust-src`) with both
(`scripts/check-std-notices.sh`) and fails naming anything in neither, and the release
workflow does the same with the toolchain it builds with: a build with another one fails. The file also carries
Microsoft's notice for the WebView2 loader, which is linked into the Windows executable.
