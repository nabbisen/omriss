# Windows checks, by machine

`.github/workflows/windows-checks.yml` runs these scripts on a `windows-latest` runner against the
`omriss.exe` the release built (RFC-090 §11, RFC-091 §3). Nobody is asked to run anything on Windows.

## The rule (RFC-091 §3)

**Every item that changes something visible on Windows adds its check to this job, with a run that
fails without the change.** A check that cannot fail proves nothing. An item's report names the step it
added and the run on which a build without the change failed; where a runner cannot see a thing, the
report says so and the architect decides, instead of handing the owner a step.

## How it works

- **Input is real**: every key and every click is `SendInput`. The one exception is posting the S of
  Ctrl+S while the Japanese input method converts (the input method takes a real one).
- **Truth is the saved file's bytes**, read back after the action.
- **The page is read, never written**, through WebView2's DevTools port (opened by the policy
  `AdditionalBrowserArguments`, set on the disposable runner).
- **What the page asks the network for is read from DevTools' events** (`Network.requestWillBeSent`,
  `Enable-CdpNetwork` and `Get-NetRequests`), which fire when the page decides to ask, before any
  connection is tried: a request to a port with no listener is seen, which is all the `remote` item needs.
- **The native file dialog is found by UI Automation** (a `#32770` window of the application) and
  driven with keys: the name is typed, Enter opens or saves, Escape cancels. UI Automation's
  `SetValue` on the dialog's controls timed out on the runner.

## Files

| File | What it is |
|---|---|
| `lib.ps1` | the helpers: input, windows, the page, the dialog, results |
| `checks.ps1` | the items: `typing`, `large`, `japanese`, `language`, `pagelang`, `settingsdialog`, `openrecent`, `textsize`, `colors`, `writing`, `fit`, `reduced`, `dialog`, `remote`, `settings`, `layouts` (also the keys the study decided, on five layouts, judged), `keystudy` (not in the default run: start the workflow with `key-study` true), `keydefaults`, `measure`, `mappanel` (RFC-080 §15.1 item 3: the Document Map as a panel in a window of 531, the default window at 200 %: the real mouse and keys), `messages` (RFC-080 §15.1 item 4: a failed save's message stands in the Writing Area, not in the status bar; Dismiss, Save As, the open panel), `announce` (RFC-080 §15.10: the UI Automation events of the real WebView2 for a failed save, the structure notice and a settings notice: one live-region event when a message arrives, none when the view changes) |
| `install-japanese.ps1` | installs the Japanese input method the `japanese` item types through |

## Results

`pass`, `FAIL`, `not-run` (with the reason) or `record` (a measurement or note: nobody judges it).
The artifact `windows-checks` holds a log, a screenshot of each check and the results.

PowerShell here is Windows PowerShell 5.1 (`shell: powershell`): no newer syntax, and the files are
plain ASCII.
