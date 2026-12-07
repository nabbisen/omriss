# RFC-064 H4 — Task Breakdown and PR Plan

Related RFC: `../../done/064-preview-html-sanitization-and-webview-trust-boundary.md` (§9e)

Lifecycle status: inherited from RFC-064.

Constraints:
- H1 and H2 are unchanged. Every HTML string the preview emits is still built
  in `preview.rs` and escaped there.
- No page script, and no CSP. The renderer simply never emits a remote
  `src` while waiting.
- Messages: both locales, plain words, never blaming the user.

## PR 1 — the renderer (`omriss-core`)

- One classifier, `image_destination(url) -> Local | Remote | Refused`, with
  §9e.1's cases as tests:
  - relative paths and fragments are local;
  - `http:`, `https:`, `//`, `\\`, `/\`, `\/` and mixed-case schemes are
    remote;
  - everything H2 drops is refused;
  - anything unclassifiable is remote.
- `section_html` (and any other public preview function: find them all and
  list them) takes `RemoteImages`. `Wait` emits the placeholder (§9e.2);
  `Load` emits the `<img>`.
- The alt text is captured from the image's inner text (§9e.3). Re-aim the
  test that records the old behaviour; do not delete it.
- A count of remote images per render, so the UI can say N.
- Property test: under `Wait`, no generated document produces `src="http`,
  `src="//` or `src="\` anywhere in the output.

## PR 2 — the UI and the proof

- The notice and the **Load remote images** button in the preview (§9e.4).
  Session-only and per document: reset on open, and never written to
  settings. It is keyboard-operable, and focus follows `focus.rs`'s rules.
- Find every place that renders Markdown to HTML by construction (every
  caller of the preview functions), and list them in the report. Each one
  must pass the choice.
- The no-network GUI check (§9e.7): a local logging HTTP server, the five
  image kinds, the request log empty before the button and filled after it.
  It is a script under `scripts/gui/`, with a broken build (the classifier
  made to say Local) that fails it.
- Measure what relative images show today (§9e.8) and report it. No change.
- `PRIVACY.md` §4, `docs/`, `known-limitations.md` if it mentions remote
  images, CHANGELOG.
- `RELEASE_CHECKLIST.md`: the owner's mid-release Windows step. Open the
  sample document with the five image kinds; no image loads; press the
  button; the remote ones load.

Gates, each PR: fmt, clippy `-D warnings` with `--locked`, `cargo test
--workspace --locked` with its counts, `check-rfcs`, `mdbook build docs`,
`check-workflows.sh`, the wasm32 build, and Windows clippy `-D warnings`.
Mutations: list each one and show that it is caught.

## Round 2 (2026-12-08)

Do RFC-064 §9f items 2–6. Item 1 is done (`8e1ec23`); items 7–10 need nothing from you.
The source-reading helper (item 6) is shared: RFC-083 round 2 and RFC-081 round 2 use it, so build it first.
Report: `.git-exclude/review-request/064-h4-remote-images-2/README.md`.
