# GUI test harness

The tools every GUI task uses to launch omriss, drive it, and collect evidence.
QA tooling, not shipped code.

**Use these and extend these.** Do not copy them into a task's temporary
directory, and never depend on a helper that lives in a scratchpad or under
`.git-exclude/tmp/`: it will not be there next time. Fix the tracked copy
instead, so the fix survives.

## Why this directory exists

Until it did, each GUI task rebuilt its own launcher and helpers in a temporary
directory. The same boilerplate was copied five times and drifted each time —
one copy isolated only one of the four XDG directories, another only *printed*
the zero-instances check instead of enforcing it — and one helper,
`atspi_text.py`, lived in a session scratchpad and was lost. The evidence
scripts for RFC-071 and RFC-076 depended on it and can no longer be re-run.

A harness rebuilt per task is debugged during the run it is meant to perform,
which is why GUI runs kept having to be repeated. Tracked, it arrives at each
task already known to work.

## Where a run happens

**By default, in a private session of its own** (`private.sh`, RFC-090 §8.4): its
own X server (a rootful `Xwayland`, on a free display), D-Bus session,
`XDG_RUNTIME_DIR` and `HOME`, and with them its own accessibility bus, file
chooser and clipboard. The machine's screen and keyboard are not used, and a run
keeps working while the screen is locked. An omriss you have open is neither
touched nor in the way.

What it still takes from the desktop:

- **One window opens, and the compositor focuses it.** Keys typed at the desktop
  at that moment go into the application under test, and are missing where they
  were meant: runs failed that way before the harness gave the focus back. With
  `niri` it focuses your previous window again as soon as the display's window
  appears, before omriss starts. Do not click into that window.
- **One invocation, one window.** Run a script once with all its cases, not once
  per case in a loop.
- **The window's size on your desktop** is the display's, 1280×900. A tiling
  compositor would give it another (it gave 1042 px, and the application's 1080 px
  window was cut), so with `niri` the harness sets it. Elsewhere it says so, and
  `gui_shot` refuses a window that is not wholly on the display.
- The private bus offers only the services a run needs. With the system's own
  list, a file chooser started an installed sync client.
- No input method, unless asked for: `GTK_IM_MODULE=gtk-im-context-simple`.
  `OMRISS_GUI_IM=mozc` starts an `fcitx5` with Mozc of the session's own, on its
  bus, display and HOME, with Japanese input on from the start; the desktop's
  input method is not reached. `fcitx5-remote` in a script then speaks to this
  one. Seen in it: the page gets no composition events, only the committed text.
- There is no window manager. The harness puts the window at the top left and
  focuses it; a window cannot be resized or maximised by the desktop.

`OMRISS_GUI_MODE=session` runs in the running `niri` session instead, as the
harness did before. It needs the screen and the keyboard.

## Prerequisites

Checked by `gui_require` before anything starts, and named when missing.

| Needed for | Requirement | Arch package |
|---|---|---|
| everything | Python with `gi` and Atspi 2.0 | `python-gobject`, `at-spi2-core` |
| everything | a built `target/release/omriss` | `cargo build --release -p omriss` |
| the private mode | `Xwayland`, a Wayland session to draw its window in, `dbus-daemon`, `at-spi2-registryd` | `xorg-xwayland`, `dbus`, `at-spi2-core` |
| the private mode, and keyboard input | `xdotool` | `xdotool` |
| the private mode, file chooser (`reduced-run.sh`) | the portal and its GTK implementation | `xdg-desktop-portal`, `xdg-desktop-portal-gtk` |
| the private mode, `gui_shot` | ImageMagick's `import` | `imagemagick` |
| `session` mode | `niri`, an X server on `:1` (on the maintainer's machine through `xwayland-satellite`), a running accessibility bus; `wtype` for the file chooser | `niri`, `xwayland-satellite`, `wtype` |

**`xdotool` matters twice.** On Arch the package also provides `libxdo`, which
the desktop application *links against* (`crates/app/Cargo.toml` lists it as
`libxdo-dev`). Without it, not only is GUI input impossible —
`cargo build -p omriss` and `cargo test --workspace` fail to link with
`unable to find library -lxdo`. The default-members gate (`cargo test` without
`--workspace`) still runs, because RFC-075 moved the components into a crate
that does not need the WebView.

## Quick start

```sh
cargo build --release -p omriss
bash scripts/gui/selftest.sh
```

Run the self-test before a GUI task, not after the first failure. Steps that
need keyboard input are reported as `SKIPPED` when `xdotool` is absent — never
as passed.

## Writing a scenario

```bash
#!/usr/bin/env bash
set -uo pipefail
. scripts/gui/lib.sh

gui_init                                         # fresh isolated state
cp crates/core/tests/fixtures/academic-paper.md "$OMRISS_GUI_WORK/case.md"
before=$(gui_sha "$OMRISS_GUI_WORK/case.md")

gui_launch "$OMRISS_GUI_WORK/case.md"            # zero before, exactly one after
gui_press button 'Abstract'
gui_wait_until "Abstract is focused" gui_tree_has "[heading] 'Abstract'"
gui_type_into entry 'Edit section text' 'hello'  # asserts the text landed
gui_press button 'Save'
gui_wait_until "saved" grep -qF hello "$OMRISS_GUI_WORK/case.md"
gui_quit                                         # stops ours, asserts zero after
```

**After every action, wait for its effect.** `gui_press` and `gui_key` return
as soon as the input is delivered; whether it *did* anything is the next line's
job. A press that succeeded and changed nothing is the failure worth catching.

## Functions

| Function | What it does |
|---|---|
| `gui_init` | checks prerequisites, makes a fresh isolated state, stops our instance on exit |
| `gui_launch [FILE]` | refuses if any omriss is running; starts exactly one (no FILE: the welcome screen), X11 backend, all four XDG directories isolated, locale pinned; requires exactly one new window |
| `gui_quit` | stops this run's instance and asserts zero remain |
| `gui_press ROLE NAME` | invokes a node's default action through AT-SPI |
| `gui_focus_node ROLE NAME` | moves focus to a node through AT-SPI and asserts it arrived |
| `gui_type_into ROLE NAME TEXT` | replaces a field's content and asserts the text landed |
| `gui_key KEYS…` | sends keys to this run's window after verifying it has focus; a modifier (and the Shift a capital needs) is set through XKB, see the first trap below |
| `gui_key` after a **Ctrl+A, Ctrl+End or Ctrl+Home** | the effect of that chord is read through the page, and the test **fails at that key**, naming the chord, if it had none (RFC-090 §23, decision 2; 0.20.0): Ctrl+A leaves the field's text all selected, Ctrl+End leaves the caret at the end, Ctrl+Home at the start. The engine now and then takes such a chord and does nothing (RFC-090 §22), and a test that went on after it failed later, somewhere else, or passed by chance. Only these three chords, with Control and nothing else held (`atspi_chord.py`'s rule); any other key is sent as before. An empty field cannot show a difference and passes, said so |
| `gui_key_retry TRIES CHORD` | the one place a chord may be pressed again: Ctrl+End (say) until it has its effect, at most TRIES times, each miss said, and a failure after the last, **which carries its evidence** (RFC-090 §24.2; so does `gui_key`'s): the page's last 20 `LATELOG` lines, the X server's modifier state (base, latched, locked: `xmods.py state`), and the window with the focus by the X server and by the compositor (the owner's socket, kept by `private.sh` as `OMRISS_GUI_OWNER_NIRI_SOCKET`). For a scenario that is about something else and needs the caret at the end (`regress-late-typing.sh`'s `to_end`) |
| `gui_focused`, `gui_focused_is ROLE NAME`, `gui_focused_within ROLE NAME`, `gui_focused_none` | which node holds focus: prints `[role] 'name'`, nothing when none; asserts "exactly this one", "exactly one, inside that dialog or menu", and "none" |
| `gui_tree`, `gui_tree_has TEXT` | the accessible tree, and a fixed-string search in it |
| `gui_text ROLE NAME`, `gui_text_contains ROLE NAME TEXT` | a node's full text |
| `gui_wait_until DESC CMD…` | polls a condition with a deadline instead of sleeping a fixed time |
| `gui_check DESC CMD…` | aborts the run unless the command succeeds |
| `gui_sha FILE`, `gui_bytes FILE` | byte evidence: a digest, and the bytes with line endings visible |
| `gui_shot NAME` | a capture of this run's window, only where a picture is the evidence |
| `gui_window_title` | the window's title |
| `gui_choose_file PATH TITLE_PART` | after the native file chooser was asked for: types PATH into it and waits for the title |
| `gui__cleanup` | stops the run's instance and its private session, then **fails the run if any of its processes dumped core** (`WebKitWebProcess` included), as `systemd-coredump` records it. `gui_init` traps `EXIT` with it; a script with a trap of its own calls it there, last |

Every function is prefixed `gui_`. An earlier copy of these helpers defined
`tree`, which silently shadowed `/usr/bin/tree` in any script that sourced it.

## Configuration

| Variable | Default |
|---|---|
| `OMRISS_BIN` | `target/release/omriss` — must be named `omriss` |
| `OMRISS_GUI_WORK` | `.git-exclude/tmp/gui` |
| `OMRISS_GUI_EVIDENCE` | `$OMRISS_GUI_WORK/evidence` |
| `OMRISS_GUI_MODE` | `private` — or `session` (see "Where a run happens") |
| `OMRISS_GUI_IM` | none — `mozc` for a private input method (needs `fcitx5`, `fcitx5-mozc`, `fcitx5-gtk`) |
| `OMRISS_GUI_DISPLAY` | `:1` in `session` mode; a private run chooses its own |
| `OMRISS_GUI_LANG` | `en_US.UTF-8` — set `ja_JP.UTF-8` for a Japanese run |
| `OMRISS_GUI_HOLD_CLIENT` | `1` — a private run holds one accessibility client (`atspi_hold.py`) from before the application starts to after it stops, as a session with an assistive technology has one; set `0` for none. Without one, GTK 3 can crash while a key is dispatched, when the harness's own readers come and go (Task 032: 13 of 60 launches, 0 of 60 with one held) |
| `OMRISS_GUI_TIMEOUT` | `15` seconds per wait |
| `OMRISS_GUI_THEME` | `light` — set `dark` for a dark run; anything else aborts. `gui_launch` sets `GTK_THEME=Adwaita:$OMRISS_GUI_THEME` on every launch, because on the X11 backend the page's `prefers-color-scheme` follows GTK's own settings, which the isolated config directory hides: without it every run is light whatever the desktop says |

The application's own output goes to `$OMRISS_GUI_WORK/omriss.log`. When a
launch times out waiting for a window, read that first: a binary that exits on
startup fails here, not where it looks like it did.

The locale is pinned by unsetting `LC_ALL`, `LC_MESSAGES` and `LANGUAGE` as well
as setting `LANG`. On a machine whose shell sets `LC_*` to Japanese, `LANG`
alone is overridden and a run silently comes up in the wrong language.

## The Python tools

All of them but `xframes.py` (which reads pixels from the X server) register as AT-SPI clients — the same
interface a screen reader uses — and are runnable on their own.

| Tool | Purpose |
|---|---|
| `atspi_probe.py [APP] [--pid=N]` | the accessible tree: roles, names, states, live-region attributes. Truncates text for readability. `--pid=N` is the one application of that process (two instances of omriss have one name on the registry) |
| `atspi_text.py APP ROLE NAME` | one node's **full** text, for asserting against |
| `atspi_caret.py APP ROLE NAME` | where one text node's caret is and how long its text is (`11 11`: at the end), so that a script waits for a key's effect instead of assuming it |
| `atspi_chord.py APP KEY [--wait S]` | whether an engine chord (Ctrl+A, Ctrl+End, Ctrl+Home) had its effect on the field that has the keyboard: the selection covers it, the caret is at its end, or at its start (RFC-090 §23). Waits up to S seconds (default 2) for the engine; exit 1 with the chord named when it had none. `--self-test` checks its rules against numbers, with no application. What `gui_key` runs after such a chord |
| `atspi_pulse.py APP SECONDS [--out FILE]` | asks the application one cheap accessibility question over and over and stamps each answer (monotonic ms): a gap between answers is a time its thread was held (RFC-093 §3 point 5) |
| `xframes.py WINDOW SECONDS [--box X Y W H] [--out FILE]` | reads a small square of a window from the X server (libX11 through ctypes) every ~2 ms and stamps each change: the frames the user could see, from the ticker of `build-late-typing.sh --ticker` (RFC-093 §3 point 5). Run with `DISPLAY` set |
| `atspi_focused.py APP [--all] [--ancestors]` | the focused node. WebKit reports a focused element's ancestors (`scroll pane`, `document web`) as focused too, so by default only the deepest is printed; `--all` prints every node with the state, `--ancestors` appends each node's ancestry. Prints nothing when nothing is focused |
| `atspi_act.py APP ROLE NAME [--focus]` | press a node, or move focus to it |
| `atspi_events.py SECONDS` | log the events an assistive technology would receive |
| `atspi_hold.py` | be one accessibility client until killed (prints `held` when registered): what `gui_init` starts for the whole run |

`atspi_text.py` and `atspi_act.py` match nodes by the same rule — role equals
ROLE, name starts with NAME — so a script never reads one node and presses
another.

## Scenarios

| Script | What it proves |
|---|---|
| `selftest.sh` | the harness itself, against a copy of a tracked fixture |
| `measure-flatpak-a11y.sh APP_ID AT_SPI_NAME [ARG…]` | RFC-074 PR 2b: the accessible tree of ANY installed Flatpak application (or `native` plus a command) in the private session; prints the registry and the tree, writes `evidence/a11y-<APP_ID>.txt`. The control for G5: a GTK 3 application (Mousepad) and a WebKitGTK one (Epiphany) show their whole tree here |
| `measure-flatpak-a11y-cause.sh` | RFC-074 PR 2b: why the sandbox's tree has no page: five runs (a bare GTK 3 + WebKitGTK window on the host, in the sandbox, with the grant; omriss without and with it). Needs omriss installed as a Flatpak |
| `measure-flatpak-a11y-versions.sh` | RFC-074 §23.3: G5 on the Flatpak of THIS machine, a measurement and not a gate: the versions of Flatpak and the portal, whether their binaries know the accessibility options, and four runs (`forced`: the manifest as it is; `unforced`; `disabled`; `ownname`: `--a11y-own-name` on the command line), each with the proxy's rulings and the web process's call to the portal's `Spawn`. Run on Ubuntu 24.04 (Flatpak 1.14.6) and 26.04 (1.16.6) by a wip branch's `flatpak.yml`; `OMRISS_A11Y_LABEL`/`OMRISS_A11Y_MONITOR` of `measure-flatpak-a11y.sh` keep each run's logs |
| `screenshot-store.sh` | not a check: takes the three store screenshots, `docs/assets/screenshot-01.png` to `-03.png` (RELEASE_CHECKLIST, "Fresh screenshots"; RFC-074 §17): English, Light, 1080×720, `academic-paper.md` copied to `/tmp/omriss-shot/` (a path with no user name): the section "1 Introduction" with the Document Map; the Settings dialog, scrolled so that no line is cut at an edge (RFC-074 §23.1); the Preview of section 3. Written to `evidence/store-screenshot-01.png` … `-03.png`; look at each, then copy them |
| `regress-second-launch.sh` | RFC-074 §21.2.3: while omriss runs with a document and typing not yet saved, a second omriss is started with another file: two processes and two windows stay, the first window's tree is intact, and a save in it writes the typing. The application's ID (`identity.rs`) must not make the application unique: **on a build with tao's `with_app_id` it fails** (the first instance panics: "Virtualdom should be set before initialization") |
| `regress-chords.sh` | RFC-090 §23, decision 2: each engine chord is checked at its key, in a section's text and in a JSON number field; each check is shown to fail on the real tree (the opposite state, no key sent), a key that is not exactly one of the three is not checked, and a field that does not have the keyboard says so. **The red proof:** `OMRISS_BIN=OUT_DIR/omriss bash scripts/gui/regress-chords.sh` on a build from `build-late-typing.sh --drop-ctrl-end OUT_DIR` stops AT the Ctrl+End, naming it (exit 1) |
| `regress-late-typing.sh [CASE…]` | RFC-090 §8.1: a key that lands between omriss deciding to write a field and the page writing it is not lost, for each kind of action and field, by the saved bytes; CRLF and lone-CR files see no false refusal; 30 rounds of save and undo lose nothing. **Run on a build from `build-late-typing.sh OUT_DIR`** (an injected key), and on one from `build-late-typing.sh --delay 2500 OUT_DIR` with `OMRISS_LATE=delay` (real keys). Both builds **log in the page** (`LATELOG <ms> …` in `omriss.log`: every key with its modifiers, every selection change, the write script); `--slow-save MS` stops every save MS after its fsync (a slow disk) and `--drop-ctrl-end` has the page take the first Ctrl+End (`--drop-every-ctrl-end`: every one, so that a chord's failure, and its evidence, is shown): the scenarios must pass on both (RFC-090 §22) |
| `regress-save.sh` | RFC-093 §4.1–§4.5, §4.7: a save is made off the window's thread. While a save is held (every save stops 2 s after its fsync), the window keeps drawing (the longest gap between frames under 100 ms) and answers the accessibility bus; a key typed while it is held reaches the field and is not in the file until the next save; a close during a save waits for it (the process ends at least 800 ms after the close, the file is whole, no temporary file is left). **Run it on a build from `build-late-typing.sh --slow-save 2000 --ticker OUT_DIR`.** Red on `--ref` a commit from before RFC-093 PR 1 (the window stops for the whole save), and red on `--no-close-wait` (the process ends at once) |
| `regress-map-drop.sh` | RFC-092 §5–§8: a section is moved by dragging its row in the Document Map with the real pointer (xdotool on the private display): a drop after a row (file, Writing Area and status line), a click that wandered over another row is a click, a drop on a section's own child is refused with the reason, Esc cancels, a release outside the Map cancels, and the Map scrolls while the pointer is held near its bottom edge. Red on a build from `build-late-typing.sh --ref` the commit before RFC-092 PR 2 (nothing moves). `atspi_rows.py APP ROLE NAME` lists every node of a role and name (the rows' buttons) with its screen box |
| `regress-map-panel.sh [opens\|keys\|closes\|stays\|saved]…` | RFC-080 §15.1 item 3 (PR 2): in a window narrower than 44.25 rem (640 px) the Document Map is a panel over the Writing Area's start edge, with the real keyboard and pointer: the strip, F9 and "Go to the Document Map" open it and the keyboard is on a row; Close, F9 and Esc close it and the keyboard returns (the strip, or the Writing Area); Enter or a click on a row opens that section and closes it; a click outside closes it; a drop inside, a release outside the tree and Esc during a drag leave it open; F6 includes it; the Writing Area's field never moves or shrinks; nothing is written to the settings, and widening the window gives the saved choice again. Red on a build before the panel. |
| `regress-messages.sh [beside\|save-as\|dismiss\|panel\|order]…` | RFC-080 §15.1 item 4 (PR 3): the messages that wait for the reader stand beside the work. A failed save is made the way a person meets one (the file is replaced by a folder under the open document; Ctrl+S, Overwrite): its message, Save As and Dismiss are in the Writing Area's landmark, under the breadcrumb and above the field, announced assertively, and none is in the Status bar; Save As (pointer) saves where it is told and the message goes; Dismiss (pointer) takes it away and does nothing else; in a narrow window with the Map open as a panel the message that arrives is announced and reached by Tab and Shift+Tab; three kinds at once stand newest first. Reads where a node is with `atspi_within.py` (a node inside one landmark: the toolbar's Save As and the message's are two). Red on a build before PR 3. |
| `regress-announce.sh [failed\|structure\|settings\|unconfirmed]…` | RFC-080 §15.10 (PR 3b): what each kind of waiting message sends to assistive technology (AT-SPI events), when it arrives and when the view changes twice while it stands, and the rules that follow: the page has its assertive and its polite live region, empty, before any message; an arrival is one element added to the one that was there, not a button; nothing is sent by a live container when the view changes. Red before PR 3b (2 to 4 live adds per view change). `unconfirmed` needs a scratch build. The measurement behind it: no form of live text sends a text-inserted or announcement event on WebKitGTK 2.54 (`measure-live-forms.sh`, `live-forms-probe.py`); Orca 51.2 speaks a live message only on those |
| `regress-speak.sh [failed\|structure\|settings\|unconfirmed]…` | RFC-080 §15.11 (PR 3c): a message is SPOKEN, once, when it arrives, and not again when the view changes, by a **real Orca whose speech goes to a file** (`silent-orca.sh`). Rules per case: Orca had not said the words before; it said them once; one `object:announcement` from omriss carried them, of the right politeness (assertive for a failed or unconfirmed save and a settings notice, polite for the structure notice); after Up and Back still once and no new announcement. The words come from the window's own accessible object (`shell/speak.rs`), the page's announcer being silent on WebKitGTK; should an engine start to speak the page's too, `arrive` reads two and fails. Red before PR 3c. Ends with `SILENT proven` (no sound stream of this run reached the owner's audio server). `unconfirmed` needs the scratch build. RFC-080 §15.11 also has `ja` (the failed save in Japanese reaches Orca's speech in Japanese). In the suite |
| `regress-sizes.sh [quick\|settings]…` | RFC-080 §15.14 (PR 4): at 175 and 200 % in a window 540 px wide (the smallest of the layout check), the toolbar has only Quick Actions' button; Quick Actions opens inside the window (its search field and rows, by their extents in the accessibility tree), and through it Settings opens inside the window (its heading with the dialog's padding round it, the five text sizes, Reset and Close). Red on a style sheet where a dialog's floor is 20 rem (wider than the window at these sizes): `settings` fails. Private session. In the suite. |
| `silent-orca.sh` | sourced by the scripts that need a real Orca: `silent_watch_start` (before `gui_init`), `silent_speech_start` (a speech-dispatcher of the run's own whose module writes the text to `$OMRISS_SPOKEN_LOG`; audio is the null driver; no audio socket in the private runtime directory; PULSE_SERVER and PIPEWIRE_REMOTE name nothing), `silent_orca_start DEBUG_FILE` (Orca with settings of its own), `silent_orca_stop`, `silent_report` (the barriers and `SILENT proven` or `SILENT NOT PROVEN`). Orca is never started any other way. **Orca's one-instance check is user-wide, not per private session**: while another session's Orca runs (another project's silent Orca, say), `silent_orca_start` aborts with "Another screen reader process is already running"; wait for it, never stop it |
| `measure-shell-announce.sh` | RFC-080 §15.11 (`OTHER_ACTIVE=1`: another window has the focus; Orca 51.2 says the announcements all the same, §15.13): a bare GTK 3 window (`announce-probe.py`) emits ATK's `notification` (polite, assertive), the older `announcement`, and `notification` on a label; prints the `object:announcement` events and what a real Orca said (silently). A measurement, not a pass or fail |
| `measure-live-forms.sh` | RFC-080 §15.10: eleven forms of a live message in a bare WebKitGTK window (`live-forms-probe.py`), and the AT-SPI events each sends. `FEATURE=IsAriaLiveRegionManagement` switches on an engine feature of that name. `ORCA=1` runs a real Orca too, silently (`silent-orca.sh`), and prints what it said. A measurement, not a pass or fail |
| `atspi_live.py APP` | the live regions of the page and the words each holds, as the tree says it |
| `atspi_where.py APP PHRASE` | where a phrase is on the screen and in the tree (`X Y W H PLACE`) |
| `regress-input-method.sh [CASE…]` | RFC-090 §8.2.5: Japanese typed through a private fcitx5 with Mozc arrives whole and is saved — at the start of a section, with Ctrl+S while composing, in a JSON value, in Search |
| `measure-save-frames.sh [HOLD_MS [RUNS]]` | RFC-093 §3 point 5: does the window draw while a save holds the application's thread? A control with no save, then RUNS saves, each read from outside on one clock: the ticker's pixels (`xframes.py`), the accessibility answers (`atspi_pulse.py`) and when the file holds the text. **Run on a build from `build-late-typing.sh --slow-save 2000 --ticker OUT_DIR`** (and on `--ticker` alone for what a save costs now). A measurement, not a pass or fail |
| `measure-external-write.sh MB [REPS]` | RFC-090 §8.2.6: what a key costs when it makes omriss write a field holding MB megabytes — opening a section, Back, Forward, undo, redo (`action_cost.py`). For reading numbers; private mode only |
| `measure-large-input.sh MB [raw\|section]` | RFC-088 PR 2: the seconds from one real keystroke plus Ctrl+S until the file holds it, for reading numbers; not a pass or fail |
| `measure-wide-page.sh [en\|ja]…` | RFC-080 §15.5 (PR 1e): does the page slide sideways at the offered text sizes (100, 125, 150 %), Wrap long lines on and off, with a long line typed, in the window it opens in and made 864, 720 and 540 px wide? Records where Quick Actions' button and the field are on the screen (`gap` = the window's width minus the button's right edge: the same in every window when the page does not slide), with a screenshot per cell; a measurement, not a pass or fail |
| `measure-launch-crash.sh RUNS [typed\|clients\|held]` | Task 032: how often does omriss die of SIGSEGV in GTK's key dispatch (`_gtk_accessibility_key_snooper`) while the harness types, and what makes it? `typed`: launch, type twenty letters, quit, RUNS times (0 of 120 in this tree's investigation). `clients`: the same, with the harness's own short-lived accessibility readers starting and exiting while the letters are typed (13 of 60). `held`: the same, with one accessibility client kept alive (0 of 60). Counts the system's coredump record of the run's processes (RFC-087 §10); judges nothing. |
| `measure-save-crash.sh` | Task 033 item 5: what a process killed between the temporary file's write and its rename leaves beside the document, and whether omriss removes it later. It holds the rename with a small preloaded library (built with gcc), kills with SIGKILL, lists the folder, starts again, saves, lists again |
| `measure-file-dialog.sh CASE` | RFC-089 §9.2.3: what the user sees when the file dialog can and cannot open, with `rfd` 0.18: `portal`, `no-portal-zenity-cancel`, `no-portal-zenity-picks`, `no-portal-no-zenity`. `OMRISS_GUI_PORTAL=none` (the no-portal cases set it) leaves the file-chooser portal out of the private session. For reading what happens; not a pass or fail |
| `regress-remote-images.sh` | RFC-064 §9e.7: a document with the five image kinds (`http:`, `https:`, `//host`, `\\host`, a relative path) is previewed with `log_server.py` listening on 127.0.0.1 and logging every connection (an `https:` image's TLS hello too). The log must be **empty** with the preview open, the placeholders must show each URL as text, and after **Load remote images** the log must hold the `http:` request and the `https:` connection. On Linux the page's own origin is a custom scheme, so the scheme-relative and backslash kinds do not reach the server here (they do on Windows: `windows-checks.yml`, item `remote`). **Run it on the build from `build-remote-images.sh OUT_DIR`** (the classifier says Local for everything): it must fail there |
| `regress-large-input.sh [MB…]` | RFC-088: one real keystroke reaches the file after Ctrl+S, in the plain file text (0.9 MB, the largest round size it still lets you edit: above 1 MB it is read-only) and in a section of 1 MB and 5 MB; above the editing limit it checks the read-only view says why and has no Edit button. It fails on a build without the vendored interpreter patch (the `input` event of a text area over about 624 KB never arrived, Task 030) and passes with it. About three minutes. `OMRISS_EXPECT=refused` expects the guard's refusal instead (PR 2: run it on a scratch build in which events are lost and the read-back fails; the guard itself is also proved without any OS input, by the in-page driver in `.git-exclude/review-request/088-text-area-input-2/evidence/`). The scratch builds come from `build-lost-events.sh`; with `--answers-collected` it also collects every page script the moment it ends, and the script must still pass: no answer is lost (RFC-090 §9.4) |
| `regress-engine-undo.sh` | 0.18.0 D.1: after Ctrl+Z, a save writes what the application's undo restored (a JSON number, a Markdown section, typing not yet saved with Ctrl+Y, and Ctrl+Z in the Search box). **Run it on the build from `build-engine-undo.sh OUT_DIR`**, in which the WebView's own undo runs as WebView2's does; on an ordinary Linux build WebKitGTK has none on Ctrl+Z and the check cannot fail |

## Starting on a modal

A scenario that starts with a modal dialog (a file that cannot be opened) has no
toolbar in the accessible tree — the modal hides what is behind it — so
`gui_launch` would time out waiting for `[tool bar]`. Set `OMRISS_GUI_READY` to what
to wait for instead (e.g. `OMRISS_GUI_READY="[dialog]"`). A file with `chmod 000`
reaches the dialog through the command-line path, the same one RFC-063 added.

## Known traps

- **Since Xwayland 26.1.0 (2026-12-18) a modifier press injected through XTEST does nothing**: `xdotool key
  ctrl+p` arrives as a `p`, and `xdotool key A` as an `a`, so every chord failed and every capital came out
  small. `gui_key` therefore locks the modifiers a chord needs with `XkbLockModifiers` (`xmods.py`),
  sends the key, and unlocks them. **A script that calls `xdotool key` itself for a chord gets the old
  failure: use `gui_key`** (or `gui__xkey -` for the window that has the focus, as the file chooser does).
  The first launch of a run with a document **checks it**: Ctrl+P must open Quick Actions, and if it does
  not the run stops at once with "the harness cannot send Ctrl on this display", and never as a failure
  of omriss. **The check's red proof is the plain path: `OMRISS_GUI_MODS=xtest bash scripts/gui/regress-commands.sh`
  stops with that sentence on an Xwayland that has the fault.** The check is skipped when
  `OMRISS_GUI_READY` is set (Ctrl+P is then not Quick Actions), and in `session` mode, which uses `wtype`.
- **`xdotool key` with several keys types at 12 ms between them, faster than the application
  keeps up with, and characters are lost.** Measured on a release build (2026-12-03, 25 bursts of
  `Z Q X` into a section's text area): at the default 12 ms, 3 and 4 of 75 letters were lost;
  at 30, 60, 100 and 150 ms, **none of 750**. The application received every key and every `input`
  event (a throwaway probe log), so nothing is lost on the way in, but the lengths those events
  carried do not grow by one per key in the bursts that lose a letter (324, 325, 325). That is consistent with the text area being
  controlled, so that a render of the previous keystroke, applied a frame later, writes its older value
  over the next key; the cause is not established. At 30–150 ms it does not happen, in a 0.9 MB section
  too (0 of 90 letters lost at 40 and 100 ms). People type
  and auto-repeat at 30 ms or more. **Type sequences with `gui_key --delay 40 …`** (`gui_type_into`
  already does). A single key needs nothing.

Things that look like a failure of the product and are not. Each cost a run.

- **AT-SPI's text of a `textarea` omits one trailing newline.** `gui_text` and
  `atspi_text.py` showed `…x` while the page's own `value` was `…x\n`
  (RFC-084 / Task 027). Whenever a trailing newline matters — a separator the
  editor added, a caret at the end — read the page's value (a script installed
  in a throwaway build), not the accessibility text. The bytes of a *file*
  (`gui_bytes`) are not affected.
- **`xdotool type` drops or garbles characters in `ja_JP`** (`gui_type_into`
  timed out, RFC-059 PR 3), while `xdotool key`, one character at a time, works.
  Measured on a machine running `fcitx5` with `mozc`: with the default
  environment `xdotool type` of "Modern" into the search field came out as
  "Men"; with `GTK_IM_MODULE=gtk-im-context-simple` (no input method) it typed
  all of it. `type` remaps keycodes on the fly, which an input method does not
  see as ordinary keys; `key` uses the real ones. So the cause is the input
  method, not omriss. **Workaround:** in a Japanese run type with `gui_key`, one
  character per call, or export `GTK_IM_MODULE=gtk-im-context-simple` before
  `gui_launch` (the harness passes it through). Not made the default: a run
  without the input method is a run of a different configuration from the one a
  Japanese user has.

## Headless runs — tried, and deliberately not adopted

GTK 3's own `broadwayd` runs omriss with no display server and no window on
screen, and it works further than expected (2026-11-07): the full WebView
content reaches the accessibility tree, and AT-SPI presses round-trip through
the event channel. **Text entry does not work.** There is no X server for
`xdotool`, WebKit exposes no `EditableText` interface, and delivering keys means
speaking broadwayd's client protocol by hand.

That is more machinery than the benefit justifies, and a half-capable backend
would make every scenario author track which helpers work where. The X11 path
above covers everything. Do not reopen this without a reason the X11 path
cannot meet.

`Xvfb` (`xorg-server-xvfb`) would be an X server with no window at all, so no run
could take the desktop's focus. It was not installed when the private mode was
written and has not been tried.

## How the rules map onto the harness

`.git-exclude/rules/project-instructions-gui-common.md` states the rules; this
is where each one is enforced, so a scenario gets it by default.

| Rule | Where |
|---|---|
| isolate every directory the app reads | `gui_launch`: config, state, cache and data; `HOME` too in a private session |
| one instance only; never act on a stale window | `gui_launch` refuses unless zero instances and zero Omriss windows exist, then requires exactly one, so the window is provably this run's. In a private session only the run's own processes are counted (by their `XDG_RUNTIME_DIR`). In `session` mode the niri window is matched by `app_id`, **not** pid — under xwayland-satellite niri reports the satellite's pid for every X11 window. The X11 window used for input is matched by the real pid |
| assert, then continue; abort at the first anomaly | `gui_check`, `gui_wait_until`, `gui_type_into`'s read-back, `gui_abort` |
| no frame-sampling loops | `gui_wait_until` polls *state*, never captures frames |
| backends | `gui_launch` runs X11; `gui_key` and `gui_type_into` drive it through `xdotool` |
| compare before and after identically | `gui_sha`, `gui_bytes`; the pinned locale and isolated state |
