# This is a patched copy

Upstream issue: https://github.com/DioxusLabs/dioxus/issues/6188 (filed 2026-12-04).

`dioxus-interpreter-js` **0.7.9**, from crates.io (checksum in
`scripts/check-vendored.sh`), with **one change**, for omriss (RFC-088).

**The change.** The desktop interpreter encodes every event's JSON as base64 with
`btoa(String.fromCharCode.apply(null, bytes))`, in `fetchAgainstHost` and in
`handleVirtualdomEventSync`. `apply` takes at most as many arguments as the
JavaScript engine allows: 638,550 in WebKitGTK's JavaScriptCore as measured,
about 125,000 in V8. Above that it throws `RangeError`, the event is never sent,
and an `input` event of a text area holding more than about 624 KB is lost. Here
the conversion is done in chunks of 8,192 bytes (`bytesToBinaryString`), in
`src/ts/native.ts` and in the built `src/js/native.js`; `src/js/hash.txt` is the
build script's hash of the `.ts` sources, updated so the build does not need
`bun`.

**What else differs from the registry's crate:** only the licence texts (the
crate shipped none; they are from the upstream repository at the commit named in
`.cargo_vcs_info.json`) and this file.

**Kept honest by** `scripts/check-vendored.sh`, which runs in CI's lint job: the
vendored crate must equal the registry's plus the diff recorded in
`vendor/dioxus-interpreter-js.diff`, and Cargo.lock's Dioxus version must still
be 0.7.9. `scripts/check-vendored.sh --update` rewrites the recorded diff; do it
only for a change someone has reviewed.

**Removal condition.** The first Dioxus release that chunks (or otherwise fixes)
this conversion. Then delete `vendor/`, its entry in the root `Cargo.toml`'s
`[patch.crates-io]` and `exclude`, and `scripts/check-vendored.sh` with its step
in `ci.yml`. After any Dioxus bump the script fails until one of those is done.
The upstream issue draft is `.git-exclude/upstream/dioxus-event-base64.md`.
