# RFC-091: A Release With No Hand Steps

**Project:** omriss — Omriss Editor
**Milestone:** 0.19.0, items 1a and 1b (owner approval, 2026-12-07)
**Status.** Proposed
**Document type:** Process and pipeline design
**Primary audience:** Architect, release engineer, QA engineer
**Depends on:** RFC-090 §11–§12 (the Windows checks), RFC-072 (the release pipeline)
**Related RFCs:** RFC-042, RFC-062, RFC-064, RFC-079, RFC-080, RFC-081, RFC-089

---

## 1. Summary

The owner's time goes to decisions, not to running a release (owner,
2026-12-05): "I don't have the time to build a Windows environment and
manually enter the keys each time it's released."

After this RFC, a release has exactly one act by the owner: **one approval
click**. Nothing is typed, downloaded, built or submitted by hand. Two parts:
- **A, the checks (item 1a):** every check that was the owner's Windows run
  runs by machine, and gates the release.
- **B, publishing (item 1b):** the GitHub Release, crates.io and the
  Microsoft Store publish from `release.yml` after that one click.

## 2. What a release asks of people today

| Step | Who | After this RFC |
|---|---|---|
| Mid-release Windows run (0.19.0 plan) | owner, by hand | §3, by machine |
| Reduced run A–I on Windows | owner, by hand (0.17.0) | §3, by machine |
| Tag commit, tag | architect | unchanged |
| GitHub Release | `release.yml`, no approval (the `github-release` environment has no reviewer) | after the approval |
| crates.io, `omriss-core` then `omriss-ui` | architect by hand, with the owner's authorisation for each | §4, by `release.yml` |
| Microsoft Store submission | owner, by hand, with the MSIX artifact | §4, by `release.yml` |

## 3. A — every Windows check by machine

`windows-checks.yml` (RFC-090 §11) is the one place Windows is checked. It
uses one method:
- input is `SendInput`, real keys and clicks;
- the truth is the saved file's bytes;
- the page is read through the DevTools port, never written;
- a native window, such as the file dialog, is read through UI Automation.

**The rule for every item that changes something visible on Windows:** its
PR adds its Windows check to this job, with a run that fails without the
change. So the checks grow with the release, never in a run at its end.

### 3.1 Built now, in item 1a

1. **The reduced run A–I** (`RELEASE_CHECKLIST.md`), by machine.
   - Files are opened through the real Open dialog, read by UI Automation.
   - Check D records what each key did. It is a record, not pass/fail, as the
     checklist says.
   - Check I's markup must show as text.
   - Check H stays `not-run` (RFC-090 §12.4).
2. **The file dialog, before `rfd` 0.18 (item 2):** open, cancel, Save As
   with a new name. Item 2's PR must keep these green.
3. **The two measurements item 10 needs** (RFC-080):
   - **text size:** whether WebView2 follows Windows' text size. Set the text
     scale, launch, read the computed `font-size` of the body and of a
     section's text;
   - **forced colors:** whether `forced-colors: active` holds under a
     contrast theme.

   These are results recorded for the architect, not pass/fail.
4. **The four contrast themes as screenshots** (Aquatic, Desert, Dusk, Night
   sky, or the runner's equivalents). Read by the architect at each release
   candidate. A theme the runner lacks is named in the result.

### 3.2 Added later, by their own items

| Item | Its Windows check |
|---|---|
| 4, remote images (RFC-064 H4) | the placeholder shows the URL, and no request leaves the WebView, read from DevTools' network events, until "Load remote images" |
| 6, one command set (RFC-081 §8) | Z undoes and Y redoes with the Japanese keyboard layout loaded, and with German QWERTZ |
| 8, presentation (RFC-079) | `lang` on the root in each locale. Narrator chooses its voice by it, so `lang` is the contract, not the voice |
| 10, RFC-080 | the text sizes and palettes, by layout reads and screenshots |

### 3.3 What a runner cannot do

The runner is Windows Server 2025, not Windows 11. It cannot be given a
Japanese display language. Each release's record names what was not checked,
and why. Nothing here becomes a step for the owner. If a check later proves
impossible, the architect decides what replaces it.

### 3.4 Cost

The job runs on every release, dry runs included, and by hand on a branch.
If the job passes 30 minutes, the reduced run splits into a parallel job;
the timeouts stay per step.

## 4. B — publishing after one click

### 4.1 One approval gate

- A new job, `approve`, runs on a new environment, `release-approval`. The
  owner is its only required reviewer, and "prevent self-review" is off,
  since the owner is also the one who approves.
- It `needs` every check: `verify`, `package`, `linux`, `windows-checks`.
- `release`, `crates` and `publish` all `need` it.
- **The click is the owner's authorisation** of that release (RFC-042 §5),
  recorded by GitHub with the name and time. The architect no longer asks
  for it in chat.
- A dry run never reaches `approve`.

The existing environments `github-release` and `microsoft-store` keep only
their secrets. One reviewer in one place, so there is one click.

### 4.2 Order after the click

1. **The GitHub Release**, as today.
2. **crates.io**: `omriss-core`, then `omriss-ui`, by **trusted publishing**:
   `rust-lang/crates-io-auth-action` exchanges the job's OIDC token for a
   short-lived crates.io token. No token is stored anywhere.
   - The job runs on the environment `crates-io`, and the trusted publisher
     on crates.io names this repository, `release.yml` and that environment.
   - It publishes from the tag's tree with `--locked`.
   - If `omriss-ui` fails after `omriss-core` is published, a rerun skips
     what is already on crates.io and publishes the rest. Rerunning is safe.
3. **The Store**: the existing `publish` job, switched on. It `needs` the
   `crates` job, so the order is fixed.

Each fails with its own name and leaves the others' results standing. A
version is not "published everywhere or nowhere" across crates.io and the
Store: no step can be undone across both. The order puts the least
reversible last but one, and the Store last because its certification can
take days.

### 4.3 Switching the Store job on

- The `publish` job is written, pinned, and refuses missing credentials. It
  has never run: its comment says it must first be confirmed against the
  manual process.
- **First run:** the first release after this RFC submits through the job. It
  is compared, by the architect, with the previous manual submission in
  Partner Center: package, version, and listing untouched.
- The listing text is not part of the job. It changes rarely and stays in
  Partner Center.

### 4.4 The owner's one-time setup

An exact guide, with each value's place named, is written by the architect
once item 1b's wiring is accepted, so that it matches what was built:
`.git-exclude/release/0.19.0/owner-one-time-setup.md`. The setup:
1. crates.io: a trusted publisher on `omriss-core` and `omriss-ui`.
2. Partner Center and Microsoft Entra: an application for the Store, and its
   five values put on the `microsoft-store` environment as secrets, and
   `STORE_PUBLISH` set to `true`.
3. GitHub: the `release-approval` environment with the owner as reviewer.

All three only the owner can do: they are the owner's accounts. Each is done
once, ever. The architect checks each afterwards from the outside (`gh`, the
crates.io API) and says what is missing, so the owner never has to verify
their own setup.

### 4.5 What stays

- The architect makes the tag commit and the tag, after green CI and a dry
  run.
- **Store automation reverses the owner's deferral of 2026-11-03** by the
  owner's decision of 2026-12-07.

## 5. Validation

- A dry run reaches neither `approve` nor anything after it, by
  `test-release-facts.sh`.
- `test-release-facts.sh` checks the wiring:
  - `release`, `crates` and `publish` each need `approve`;
  - `approve` needs every check;
  - `publish` needs `crates`;
  - no publishing job has an `environment` with a reviewer of its own.

  Mutations, each caught.
- Before each publish, `crates` asks crates.io whether that version exists. A
  script test, with crates.io's answer faked, covers both cases: present, so
  skipped; absent, so published.
- §3.1's checks fail on a build without what they check, where there is such
  a build:
  - the reduced run's check I on a build that renders markup;
  - the dialog on a build that cannot open.

  Say where there is none.

## 6. Acceptance criteria

1. No step of `RELEASE_CHECKLIST.md` asks the owner to run, type, download or
   submit anything.
2. A release's owner action is one click, on `release-approval`.
3. The first release under this RFC publishes to GitHub, crates.io and the
   Store from `release.yml`, and the architect's comparison (§4.3) is in its
   record.

## 7. PR 1 and PR 2 accepted (2026-12-07)

**PR 1, every Windows check by machine** (`0c4d0d5`):
- the reduced run A–I through the real Open dialog;
- the dialog's open, cancel and Save As;
- the measurements, recorded in RFC-080 §10.

Red on a build that renders markup (`47721750129`, check I) and on one that
cannot open (`47722556943`). Green in about 15 minutes (`47723367318`), so no
parallel job.

The dialog is driven by real keys: UI Automation's `SetValue` timed out on
the runner, so Cancel is Escape. That is how a keyboard user cancels anyway.

**PR 2, publishing after one click** (`e74ae99`):
- `approve` on `release-approval`, then `release`, `crates` (trusted
  publishing; skips a version crates.io already has) and the Store;
- 21 wiring mutations caught; the publish script's cases with crates.io's
  answer faked.

Decision: **`crates` also needs `release`**. The dev team's reading of §4.2
is right: the order is enforced, not just intended.

Until the owner's one-time setup (§4.4) is done:
- a referenced environment that does not exist is created by GitHub with no
  reviewer, so `approve` would not wait;
- `crates` fails without a trusted publisher.

The architect checks the setup from outside (`gh api`, crates.io) before
the next tag, as `RELEASE_CHECKLIST.md` says. No tag is made before it
passes. Guide: `.git-exclude/release/0.19.0/owner-one-time-setup.md`.

## 8. The approval click withdrawn; the Store by a work account (2026-12-24)

### 8.1 What the owner said

- **The click, refused.** "Considering the development and release workflow,
  this is a double effort." The owner already authorizes each tag in words,
  before the architect makes it. The click would be a second act for the
  same decision.
- **Part C, failed.** Partner Center answered: "To manage users, sign in
  with your associated Microsoft Entra ID (formerly Azure AD) credentials."
  The account signs in with a personal Microsoft account. Asked, the owner
  chose to try a work account (§8.4).
- **Part B, done** (the owner's word; crates.io shows trusted publishers only
  to a signed-in owner, so the first release's `crates` job is the proof).

### 8.2 Decision: the owner's words are the one act

- **The owner's authorization, in words, to the architect, is the release's
  one owner act** (RFC-042 §5), as before this RFC. The architect records it,
  with the date and the owner's words, in the release's record, and only then
  pushes the tag. GitHub's record of a click is replaced by that record and by
  the tag itself.
- **`approve` and `release-approval` are removed.** Kept without a reviewer,
  they would claim a gate that does not exist: a job named "approve" that
  waits for nobody, and a workflow comment that says "the owner's click".
  Software that misleads its reader is not kept. (A job that names an
  environment that does not exist makes GitHub create it with no reviewer;
  §7 already said so.)
- **Only a pushed tag publishes.** Without the click, a manual run with
  `dry_run` unticked would publish on the word of whoever starts it. So:
  - every manual run (`workflow_dispatch`) is a dry run, and the `dry_run`
    input is removed: a box that can be unticked is a box that misleads when
    unticking it does nothing, and dangerous when it does something;
  - `release`, `crates` and `publish` run only when the event is the push of
    a tag; a rerun of that run keeps its event, so rerunning stays safe;
  - they `need` every check directly: `verify`, `package`, `linux`,
    `windows-checks`; the order `release` → `crates` → `publish` stays.
- **The three publishing environments accept release tags only.** On
  `github-release`, `crates-io` and `microsoft-store`, the deployment rule is
  "selected tags", the pattern `[0-9]*.[0-9]*.[0-9]*`. A job on any branch
  that names one of them is refused by GitHub, before any secret or token
  exists. This matters most for `crates-io`: the trusted publisher on
  crates.io names the repository, `release.yml` and that environment, so
  without the rule a `release.yml` edited on a branch could ask for a token.
  The architect sets the rule (it costs the owner nothing) and checks it from
  outside before every tag (`RELEASE_CHECKLIST.md`).

### 8.3 What the owner loses, and why that is acceptable

- **A gate between the checks and the publishing.** Before, the owner could
  look at the green run before clicking. Now the architect makes the tag only
  after green CI and a green dry run of the same commit, and the tag's own
  checks still stop every publishing job if they fail. A release no longer
  waits for a second look that the owner has said they will not give.
- **A record kept by GitHub.** Replaced by the architect's record of the
  owner's words (§8.2).

### 8.4 The Store: a work account

Partner Center creates the application CI uses only for a user of a
Microsoft Entra tenant who is a Manager and the tenant's global
administrator. Microsoft documents creating that tenant from Partner Center,
"at no additional charge"
(learn.microsoft.com/windows/apps/publish/partner-center/create-new-azure-ad-tenant).
Its pages describe it for organizations and say nothing about individual
accounts either way, so whether it works is found by trying.

- The owner tries, by the steps in
  `.git-exclude/release/0.19.0/owner-one-time-setup.md`, part C.
- **The Store does not hold the release.** Until the five secrets and
  `STORE_PUBLISH` exist, `publish` is skipped, and the MSIX of each tag's run
  is a complete, checked package to upload by hand.
- If Partner Center refuses the tenant for this account type, the Store is
  updated by hand, when the owner chooses, and §4.3's comparison waits for
  the first automated run.

### 8.5 Acceptance criteria, amended

- §6.2 becomes: **a release's owner act is the authorization in words;
  nothing else.**
- §6.3: the first release publishes to GitHub and crates.io from
  `release.yml`; the Store from `release.yml` once §8.4 succeeds.

### 8.6 Order to the dev team (PR 4)

1. `release.yml`: remove `approve`; remove the `dry_run` input, so every
   manual run is a dry run, and derive the dry run from the event
   (`RELEASE_DRY_RUN` included); `release`, `crates`, `publish` run only on a
   tag push and need `verify`, `package`, `linux`, `windows-checks`; the
   header comment says what is true now (no click; the owner's words; the
   environments' tag rule, which the workflow cannot itself enforce).
2. `scripts/test-release-facts.sh`: the wiring per §8.2, with mutations,
   each caught: a publishing job that runs on a manual run; one that stops
   needing a check; the order broken; a `dry_run` input returned; any job on
   an environment named `release-approval`; a publishing job without an
   environment.
3. `RELEASE_CHECKLIST.md`: no click. The architect records the owner's
   authorization before the tag, and checks from outside, before every tag,
   that each publishing environment has the tag rule and no reviewer.
4. Proof: a dry run on the branch (every publishing job skipped, by the
   event), and the self-tests red on each mutation.

### 8.7 Part C done; the Store's credentials proved before anything publishes (2026-12-24)

The owner made the work account and the application. Checked from outside:
the five secrets are on `microsoft-store`, and `STORE_PUBLISH` is `true`.
Their values cannot be read, by design, so whether they work is unproven
until a job uses them.

Decision: **prove them before the first irreversible step**, not at the
last one. A new job, `store-check`, on `microsoft-store`:
- runs on the tag push only, after every check and before `release`; and
  `release` needs it when `STORE_PUBLISH` is `true`;
- only reads: it signs in (`msstore reconfigure`) and asks for the app by
  `STORE_PRODUCT_ID` (`msstore apps get`), and fails, naming the step, if
  either is refused; it also fails if a submission is already pending in
  Partner Center, since `publish` would then fail after crates.io;
- creates nothing, submits nothing.

So a wrong Key or ID stops the release before GitHub, crates.io or the Store
has anything, and the owner hears it at once, not after crates.io is done.

Order to the dev team: item 5 of PR 4, with mutations: `release` stops
needing `store-check`; `store-check` runs on a manual run; `store-check` has
a step that publishes.

### 8.8 The tag rule set, and proved (2026-12-24)

Set by the architect on `github-release`, `crates-io` and `microsoft-store`
(the owner: "Yes if reasonable and after successfully verified"): deployment
"selected branches and tags", one rule, tag `[0-9]*.[0-9]*.[0-9]*`; no
reviewer; the five Store secrets untouched. Only `release.yml` names these
environments, and only in jobs that a dry run skips, so a dry run is
unchanged.

Proved by a throwaway branch, `0.0.0-env-probe`, whose four jobs named an
environment each and only printed a line (no secret read):
- `github-release`, `crates-io`, `microsoft-store`: refused, each with
  GitHub's "Branch "0.0.0-env-probe" is not allowed to deploy to … due to
  environment protection rules"; nothing ran;
- a control environment with the same pattern as a branch rule: ran, so the
  pattern matches a version-shaped name.

Afterwards the branch, its run, the four deployment records and the control
environment were deleted; the environments are again the three.

### 8.9 PR 4 accepted (2026-12-24)

`909c8a0`, `abf28df`. Reviewed: `release.yml` (no `approve`, no `dry_run`;
the dry run derived from the event in one expression; the three publishing
jobs on a tag push only, each needing every check; `store-check` before
`release`), `scripts/store-check.sh` (one `msstore apps get`, read
case-blind, never printed whole), the test (188 ok; 65 mutations, each
printing what caught it), `RELEASE_CHECKLIST.md`. Runs checked at their
heads: dry run `51593372996` (every check green; `store-check`, `release`,
`crates`, `publish` skipped by the event), CI `51594283452`, the runner
measurement `51593368485` (a refused sign-in ends the job, `-1` after
20.6 s). Gates re-run here: release facts 188 ok, workflows, RFCs, the
tag-commit test.

Decisions on the dev team's questions:
- **a. `release` needs `store-check` always**, and `store-check`, with the
  Store off, passes at once with a notice. Right: §8.7's "when" would need
  an `always()`-style `if`, which is the harder thing to get right. The
  notice says the Store is not used, which is true; nothing is claimed.
- **b. The reason is corrected:** `msstore publish` deletes a pending draft
  and makes its own, and fails only if the delete is refused. So the check
  protects a draft someone was preparing as well as the order. The check
  stays; §8.7's sentence is read with this one.
- **c. Not stricter before the first tag.** A never-published app may omit
  both submission keys; the `id` requirement already refuses a wrong kind
  of answer. The first tag's `store-check` is the proof, read by the
  architect in its log.
- **d. The CLI is pinned, and its bytes checked: PR 4b, before the tag.**
  The action is pinned to a commit, but it installs `msstore` at `latest`
  from a GitHub release that is not immutable, and that program is handed
  the Store's secret. A pin to a version alone would still trust bytes that
  can be replaced. So both jobs install `MSStoreCLI-win-x64.zip` of
  `v0.4.5` (the version measured on the runner) themselves, check it
  against a SHA-256 recorded in the repository, and put it on `PATH`; the
  action goes. Mutations: another version; the hash changed; the check
  removed; the action returned.
- **e. ROADMAP corrected** by the architect (items 1b, "The owner's part").
- **f. Accepted.**

Order to the dev team: PR 4b, the item d above. It holds the 0.19.0 tag.

### 8.10 PR 4b accepted; a fault of PR 4 found by the dev team (2026-12-26)

`3e75504`. Both Store jobs now use the CLI pinned in `scripts/msstore-cli.pin`
(`v0.4.5`, `MSStoreCLI-win-x64.zip`). `install-msstore.sh` downloads it
over https only and compares the SHA-256. On a mismatch it deletes the file
and unpacks nothing. It also refuses an entry outside the folder, and
requires `msstore.exe` to report the pinned version. The action is gone.
Checked here:
- the pinned hash equals GitHub's own `digest` for the asset;
- release facts 248 ok, workflows, RFCs.

Runs checked at their heads:
- CI `51866337066`;
- the runner proof `51866339731`. Same bytes as the old action's
  `msstore.exe`; Authenticode `Valid`, Microsoft; the PATH reaches
  PowerShell and bash.
- the red run `51867004657`: one digit of the pin changed, so both jobs
  refuse at the install.

**PR 4's fault, which the architect's review 135 also missed:** `store-check`
had no checkout, so on the tag it would have failed at its first script.
It would have failed safe, before anything was published, but it would
have held the release on the day. Fixed here. The wiring test now requires
the checkout of the tag, without the token, and for `publish` beside the
package, not over it. Each is a mutation. Lesson for the review: a job that
calls `scripts/…` needs the files, and a dry run that skips the job cannot
show it is missing them.

Decisions on the dev team's questions:
- **a. The dry run rehearses the install: PR 4c, before the tag.** Without
  it, a pin that rotted is first heard at the tag. The tag is then already
  pushed at a commit whose pin is wrong, and the fix needs either a new
  version or a moved tag, and a tag is never moved.
  The project's rule is that a rehearsal runs what can fail
  (`flathub-evidence`). One step in `package`, which runs on every dry run;
  no secret; the cost is one download per release run.
- **b. `publish` downloads again: accepted.** A loss of the asset in the
  minutes between is recoverable: rerun `publish`, or upload the run's
  MSIX by hand.
- **c. No Authenticode check.** The hash, recorded by a person who looked
  at the file, is the stricter of the two.

### 8.11 PR 4c accepted (2026-12-26)

`6a92330`. `package` runs `install-msstore.sh` in every run: unconditionally,
with no secret, no `continue-on-error`, and after the checkout. The wiring
check requires exactly one such step, and its 7 mutations are each caught
(255 ok). Runs checked at their heads:
- dry run `51872043368`: green, with the step in 3 s, and the four
  publishing jobs skipped;
- one digit of the pin changed, run `51872046111`: `package` red at the
  step;
- CI `51872040675`: green.

`msstore` stays on `package`'s PATH, unused, so that the command is the
Store jobs' own. Accepted.

Nothing more of RFC-091 holds 0.19.0. The tag waits for the tag commit, a
dry run of `main`, and the owner's authorization in words (§8.2).

### 8.12 0.19.0 released through the pipeline; PR 5 ordered (2026-12-26)

The tag `0.19.0` (signed, on `0cb4628`) ran release run `51881960378`. All
nine jobs are green: verify, package, linux, flathub-evidence,
windows-checks, store-check, release, crates, and publish. The tag's
Flatpak `51881960422` is green on both architectures.
- **The GitHub Release** is titled "0.19.0", with the tarball and its `.sha256`.
- **crates.io** has omriss-core 0.19.0 and omriss-ui 0.19.0.
- **`store-check`** ran for the first time and passed: the sign-in worked,
  the Store answered for the app, and no submission was pending.
- **`publish`** created the submission, uploaded `omriss-0.19.0.msix`, and
  committed it (CommitStarted, then PreProcessing).

The owner checked the Store side and confirmed it on 2026-12-26. This
first run through the pipeline is the comparison §4.3 asked for. Nobody
did anything by hand from the tag onwards.

**What the pipeline still leaves stale: "What's new in this version."**
For a packaged app, the Store builds a new submission as a copy of the
last one, listings included. So `msstore publish` carries the previous
submission's release notes forward, under the new version. That text
describes another version, and the listing must not mislead. The owner
asked on 2026-12-26 for this field to be set as well. It should name the
version and link to the GitHub Release; nothing more.

Decisions:
- **a. The text** is the following, for version V:
  `omriss V. Release notes: https://github.com/nabbisen/omriss/releases/tag/V`.
  - It is built from `needs.verify.outputs.version` (the tag) and
    `github.server_url`/`github.repository`. Nobody writes it.
  - The same text goes in every listing language the submission has.
  - Nothing is translated: the notes behind the link are in English.
  - The link points at the release that `release` has already made,
    because `publish` needs `release`.
- **b. The way, with the pinned CLI 0.4.5** (read in its source at
  `v0.4.5`). The CLI has no flag for release notes. For a packaged app,
  `submission update` replaces the whole draft with the JSON it is given.
  `submission updateMetadata` goes the same way for a packaged app.
  1. `msstore publish <msix> -id <id> --noCommit` uploads the package and
     leaves the draft uncommitted.
  2. `msstore submission get <id>` writes the draft's JSON to stdout.
  3. A script sets `Listings.<lang>.BaseListing.ReleaseNotes` to the text,
     in every language (the keys are PascalCase, by the CLI's
     `UpperCaseNamingPolicy`). It changes no other field.
  4. `msstore submission update <id> -` writes the draft back.
  5. `msstore submission get <id>` again. The job fails unless every
     listing now reads exactly the text, and the package is still there.
  6. `msstore submission publish <id>` commits the draft. Then
     `submission poll` (or the status) runs until the Store is past
     CommitStarted, as `msstore publish` did on 0.19.0.
- **c. It fails loudly; it never goes on with the old text.**
  - The job fails, before the commit, if any of these holds:
    - there is no listing, or a listing has no `BaseListing`;
    - the JSON cannot be read;
    - the CLI's update refuses. For example, a `Pricing.PriceId` that does
      not round-trip: the CLI stops there, by its own design.
  - A failure leaves our own draft uncommitted. Rerunning `publish` is the
    recovery, because `msstore publish` replaces a pending draft (§8.9 b).
  - The job never commits a submission whose text it has not read back.
- **d. The logic lives in a script, as `store-check` does.** That is
  `scripts/store-release-notes.sh`, or one new mode of an existing Store
  script. The dev team chooses the name.
  - `test-release-facts.sh` runs it against a fake `msstore` in every case
    above, each with a mutation:
    - two languages;
    - no listing;
    - a listing without `BaseListing`;
    - a refused update;
    - a read-back that differs;
    - the text, the version, and the URL.
  - The wiring check requires `--noCommit` on `msstore publish` in
    `publish`, the script after it, and the commit last.
  - The dry run cannot rehearse this against the Store. The fake is the
    rehearsal, and the next tag is the proof.
- **e. 0.19.0's submission is not touched.** It is committed and in
  certification. Changing its text needs a new submission, and with it
  another certification. Whether to do that is the owner's question,
  asked on 2026-12-26.

The dev team investigates before it builds. It reports on these points,
from the CLI's source at `v0.4.5`, and does not guess:
- that `--noCommit` leaves the draft with the package;
- what `submission get` prints on stdout, and in what shape;
- that the update keeps `ApplicationPackages`, and the package's upload
  state, as it found them;
- what `submission publish` returns.

If any of these differs from b, the dev team stops and reports. It does
not choose another way.

Also seen in `publish`'s log: GitHub forces `actions/checkout` and
`actions/download-artifact` (Node.js 20) onto Node.js 24 and warns. This is
not a fault today, and it is recorded for the next pin update (RFC-089).

§8.12 e, settled on 2026-12-26: the owner set 0.19.0's "What's new" text
in Partner Center by hand, and the submission is in the Store's review.
From the next release, PR 5 sets the text. That submission must be
finished before the next tag: while one is pending, `store-check` refuses
the release (§8.7), as it should.

### 8.13 PR 5's investigation: the order amended (2026-12-26)

The dev team investigated and stopped, as §8.12 asked (review 139). The
CLI's source agrees with §8.12 b on all four points. But §8.12 b puts a
second `PUT` of the draft **after** the zip is uploaded. Microsoft
documents create → `PUT` → upload → commit, and does not describe a `PUT`
after the upload. `msstore publish` makes its own `PUT` before it
uploads. The architect's §8.12 had not seen that this order was new.

A guess there would be paid for on release day, after GitHub and
crates.io have published, and a rerun would fail the same way. So:

**D. The documented order, restored.** The last three steps are `PUT`,
upload, commit:
1. `msstore publish <msix> -id <id> --noCommit -o <dir>`. The CLI makes
   its draft, makes its `PUT`, uploads, and keeps `<dir>/Upload.zip`
   (v0.4.5 deletes only its staging folder).
2. `submission get` reads the draft. The script records its `Id` and its
   `ApplicationPackages`, and sets `ReleaseNotes` in every listing
   (§8.12 a).
3. `submission update` writes it back (the `PUT`).
4. `submission get` again. The job fails unless all of these hold:
   - every listing reads the text;
   - `ApplicationPackages` is unchanged;
   - the `Id` is the same.
5. **The CLI's own `Upload.zip` is uploaded again to `FileUploadUrl`, the
   same bytes.** The upload is made as `AzureBlobManager` makes it: one
   block blob, with `+` replaced by `%2B`. The dev team reads the headers
   at v0.4.5 and matches them.
6. `submission publish` commits, after a check that the pending
   submission's `Id` is still ours.
7. Our own reads of `Status` and `StatusDetails.Errors`, with a step
   timeout. The job fails on `CommitFailed`, on `PreProcessingFailed`, or
   on any error. The CLI's `poll` returns 0 for those, so it is not used
   to decide.

Rules:
- **`FileUploadUrl` is a credential.** It is masked (`::add-mask::`) as soon
  as it is read. It never reaches a log, and no output of the CLI's is
  printed whole. The JSON is written back with `ensure_ascii`.
- **Tests.** A fake `msstore`, and a fake upload, run every case of §8.12 d
  and these too:
  - a package changed by the `PUT`;
  - a changed `Id`;
  - a failed upload;
  - each failing status;
  - the URL appearing in any output.
  
  Each case has its mutation.
- **The wiring check** requires `--noCommit` and `-o` in `publish`, then the
  script, and nothing that commits before the script.

Recovery is unchanged: rerun `publish`. Any failure comes before the
commit, so the draft is ours, and `msstore publish` replaces it (§8.9 b).
The re-upload sends bytes the CLI has already sent to the same URL, so it
changes nothing that the documented order does not already allow.

### 8.14 PR 5 accepted; PR 5b ordered (2026-12-26)

`46d868a` (review 140) is accepted.
- `publish` runs `msstore publish … --noCommit`, then
  `scripts/store-release-notes.sh`, which does all of §8.13 and commits
  last.
- Tested against a fake `msstore` and a fake `curl`: 403 ok and 163
  mutations caught, on LF and on CRLF checkouts.
- CI is green, and so is a dry run.

**§8.13 amended.** `msstore publish` has no `-o` at v0.4.5. The CLI writes
`Upload.zip` under `<temp>/MSStore/TempUpload/<random>/`, where `<temp>`
is .NET's `GetTempPath()` (`TMP`, then `TEMP`), and keeps it there.

PR 5b, before the next tag:
- **a. The temp root is set, not guessed.**
  - The `publish` job creates one empty directory under `runner.temp`.
  - Both Store steps are given that directory as `TMP` and `TEMP`. The
    CLI's step is PowerShell, so .NET reads them there.
  - The script is given the same directory explicitly. It does not read it
    from `TMP` in Git Bash, where MSYS may rewrite it.
  - The script's header then says only what is true.
  - The wiring check requires one value in all three places, and each
    requirement has its mutation.
- **b. The Windows paths are rehearsed.** In `package`, on
  `windows-latest`, in every release run and dry run, without a secret:
  - the script's cases run against the fakes, without mutations, on Git
    Bash;
  - one call of the real `curl`, with the script's own config and
    arguments, is made to an https address that cannot answer. It must
    fail to connect, not on an option or a file it cannot read.
  - A dry run then proves `cygpath`, `find`, the temp root and `curl -K -`
    with `-T`, all before a tag reaches them.

The Store's own answers stay unproved until the next tag, and the script
says which side of the commit any failure is on. That is accepted.

### 8.15 PR 5b accepted (2026-12-26)

`d24ebf2` (review 141) is accepted.
- **a.** The CLI's temp root is one empty folder under `runner.temp`. It is
  given to both Store steps as `TMP`/`TEMP`, and to the script as
  `STORE_UPLOAD_ROOT`, the only place the script reads it from.
- **b.** `package` runs the notes script's cases on `windows-latest` in every
  run, including one real `curl` call. Dry run `51935349133` passed it.

The rehearsal found two defects before any tag did, both fixed:
- Windows Python's `\r` would have left the upload address unmasked;
- MSYS rewrote an argument that looked like a path.

Nothing more of RFC-091 holds the next tag. The Store's own answers are
proved by that tag.

**b. Ordered, not holding a tag:** `lint` takes 35 minutes, mostly from the
release scripts' mutations. Move `test-release-facts.sh --mutations` into
its own CI job, parallel to `lint`, with the same trigger and no
condition. `lint` keeps every other check. No test is dropped, and no
mutation is sampled.

### 8.16 PR 5c accepted (2026-12-26)

`b8d2a82` (review 142). `lint` runs `test-release-facts.sh --cases`, and a
parallel job, `release-mutations`, runs `--mutations`.
- Neither run drops anything: the distinct checks of the two together
  equal one full run (439), and all 198 mutations are caught.
- `ci_split` guards the split.
- `lint` went from 35 to 18 minutes, and `release-mutations` takes 13.5
  minutes beside it.

### 8.17 The next authorization (2026-12-26)

The owner authorized the tag and the publishing in words. The owner then
made it exact: the authorization is for the next release with app changes
(0.20.0), not a 0.19.1 that would publish the same app again. That
release is the first real run of the Store's "What's new" step.
