#!/usr/bin/env bash
# RFC-074 §19.3, §20: the evidence for the owner's update of the Flathub package, prepared and never edited.
#
#   scripts/flatpak-evidence.sh OUT_DIR
#
# Run on the release (a pushed tag) and on every manual run (all dry runs), in a checkout of the tag (or the branch a dry run
# rehearses). It READS the manifest at `packaging/flatpak/io.github.nabbisen.omriss.yaml`, whoever wrote it, and never writes it:
# the file is the owner's (RFC-074 §19.3, §20.1.1). It:
#
#   1. generates `cargo-sources.json` from this tree's Cargo.lock (scripts/flatpak-sources.sh, pinned);
#   2. builds the manifest with them (flatpak-builder, as flatpak.yml does) and lints it and what it built
#      (scripts/check-flatpak.sh);
#   3. says who wrote the manifest (the trailer of the newest commit that touched it) and, if it names a commit, whether that
#      is this tree's.
#
# OUT_DIR gets `cargo-sources.json` (what the owner adds to the Flathub repository), `commit.txt` (the commit and the ref),
# `manifest.sha256` and `result.md` (the result, in words). The exit status says whether it passed; the workflow's job does not
# block the release on it (Flathub's queue is external, RFC-074 §1; Logolig 1.34.0: the job a rehearsal skipped was the one that
# failed, so it runs on dry runs too). It holds no credential and touches nothing outside OUT_DIR and its build folder.
#
# Needs: flatpak, flatpak-builder, org.flatpak.Builder, org.gnome.Platform//51 and org.gnome.Sdk//51 (flatpak.yml, "Flathub,
# the GNOME runtime and the linter"), python3, curl.
set -uo pipefail
cd "$(dirname "$0")/.."
out=${1:?usage: flatpak-evidence.sh OUT_DIR}
mkdir -p "$out"; out=$(cd "$out" && pwd)
manifest=packaging/flatpak/io.github.nabbisen.omriss.yaml
work=${FLATPAK_EVIDENCE_WORK:-$(mktemp -d)}
status=0
lines=()
note() { lines+=("$*"); echo "flatpak-evidence: $*"; }
failed() { status=1; note "**FAIL** $*"; echo "::warning::flatpak-evidence: $*"; }

commit=$(git rev-parse HEAD)
ref=${RELEASE_REF:-$(git describe --tags --exact-match 2>/dev/null || git rev-parse --abbrev-ref HEAD)}
printf '%s\n%s\n' "$commit" "$ref" > "$out/commit.txt"
note "ref \`$ref\`, commit \`$commit\`"

# Whose file it is. Informational: the owner's trailer is checked by check-flatpak.sh where the history is whole.
if [ -f "$manifest" ]; then
  sha256sum "$manifest" | cut -d' ' -f1 > "$out/manifest.sha256"
  newest=$(git log -1 --format=%H -- "$manifest" 2>/dev/null || true)
  by=$(git log -1 --format='%(trailers:key=Manifest-by,valueonly)' -- "$manifest" 2>/dev/null | tr -d '\n' || true)
  note "manifest \`$manifest\`, sha256 \`$(cat "$out/manifest.sha256")\`, newest commit touching it \`${newest:-none}\`, trailer Manifest-by: \`${by:-none}\`"
  named=$(sed -n 's/^[[:space:]]*commit:[[:space:]]*\([0-9a-f]\{40\}\).*/\1/p' "$manifest" | head -n 1)
  if [ -z "$named" ]; then note "the manifest names no commit: it builds this tree, as the checkout is"
  elif [ "$named" = "$commit" ]; then note "the manifest's commit is this tree's"
  else failed "the manifest names commit \`$named\`, this tree is \`$commit\`: set the manifest's tag and commit to this release's"; fi
else
  failed "there is no manifest at $manifest"
fi

if [ -f "$manifest" ]; then
  if bash scripts/flatpak-sources.sh packaging/flatpak/cargo-sources.json; then
    cp packaging/flatpak/cargo-sources.json "$out/cargo-sources.json"
    note "cargo-sources.json generated from this tree's Cargo.lock ($(sha256sum "$out/cargo-sources.json" | cut -d' ' -f1))"
    if (cd packaging/flatpak && flatpak-builder --user --install --force-clean --disable-rofiles-fuse --install-deps-from=flathub \
          --state-dir="$work/state" "$work/build" "$(basename "$manifest")"); then
      note "the manifest builds"
      if bash scripts/check-flatpak.sh "$work/build"; then note "the manifest, the MetaInfo, the desktop file and what was built pass the checks and Flathub's linter"
      else failed "scripts/check-flatpak.sh found something (above)"; fi
    else
      failed "flatpak-builder did not build the manifest (above)"
    fi
  else
    failed "cargo-sources.json could not be generated (above)"
  fi
fi

{
  echo "# Flathub evidence: $ref"
  echo
  [ "$status" = 0 ] && echo "**Result: passed.**" || echo "**Result: FAILED.** The release is not held by it; the owner's update waits for a fix."
  echo
  for l in "${lines[@]}"; do echo "- $l"; done
} > "$out/result.md"
[ -z "${GITHUB_STEP_SUMMARY:-}" ] || cat "$out/result.md" >> "$GITHUB_STEP_SUMMARY"
exit "$status"
