# RFC-090: Text Fields the Page Owns While the User Types

**Project:** omriss — Omriss Editor
**Milestone:** file integrity, taken in under the 0.19.0 freeze's exception (owner's rule); 0.18.1 (owner, 2026-12-04; §7)
**Status.** Proposed
**Document type:** Defect design
**Primary audience:** Architect, Rust developer, QA engineer
**Depends on:** RFC-088
**Related RFCs:** RFC-059, RFC-068, RFC-076, RFC-080, RFC-081

---

## 1. Summary

**What goes wrong.** While a person types, omriss sometimes writes an older
text back into the field. It happens when the machine is busy or slow, at
40 and 60 ms between keys, which is a normal pace. The older text erases the
newest letter, and moves the caret to the end of the field, so everything
typed afterwards lands in the wrong place.

The field, the draft and the file then agree with each other, so RFC-088's
guard sees nothing, and Save says "Saved". The person has to notice. This is
in 0.17.0 and 0.18.0.

**The fix.** While a field is on screen, the text in it belongs to the page.
omriss writes into a field only when the text changes for a reason other than
typing in that field, and then it writes deliberately, once.

**Source:** Task 031 (2026-12-04), `.git-exclude/review-request/031-fast-typing/`.

## 2. The cause (Task 031 §2)

Every text field omriss edits is *controlled*: `value: "{draft}"`. In
Dioxus 0.7.9, `value` is a *volatile* attribute. **Every render of the
component writes it**, if it differs from what the field holds at that
moment. This is not limited to the render the keystroke caused.

The sequence:
1. An `input` event reaches Rust at once.
2. The render it causes comes back over the event channel.
3. The page applies that render in the next animation frame.

A key pressed inside that window is overwritten by the value from before it:

```
13.0 ms  page: "h" typed, field ends "…ah"
16.2 ms  omriss renders the draft "…ah"
25.0 ms  page: "b" typed, field ends "…ahb"
26.0 ms  page applies the render: writes "…ah" over "…ahb"   <- "b" is gone, caret to the end
```

The window is render time plus transport plus up to one frame. It widens on
a slower machine and with a larger text. Typing speed only decides whether a
key falls inside it.

## 3. Design

1. **A field omriss edits is uncontrolled while it is mounted.**
   - Its text is set once, when the field is created (`initial_value`).
   - No render writes `value` again. A source test forbids `value:` on
     every such field.
   - The draft still follows the field through `oninput`, as now.
2. **Every other change is an external write, made on purpose.** These are
   changes the field did not make itself:
   - the field now shows another section or value;
   - undo and redo;
   - Reload after an external change;
   - a structural edit that changes the text shown;
   - any commit that changes the text, rather than only storing it.

   They all go through **one function**, `show_text(field, text, caret)`.
   It writes the text through one constant page script, with the data
   passed through the eval channel (RFC-060 §12), and places the caret where
   that change says. It applies even when the new text equals an older one,
   because it is a command and not a comparison.
3. **An external write never races typing.** Every external change above is
   started by an action that first commits pending typing through RFC-088's
   gate. So when `show_text` runs, the page and the draft agree, and nothing
   typed is lost. A test holds each external source to it.
4. **The sources are found by construction**: every writer of a draft other
   than the field's own `oninput`. The implementation lists them. A writer
   that does not go through `show_text` fails a source test.
5. **Every field the user types into is covered.** The eight controlled
   fields today:
   - the section body;
   - plain file text;
   - three JSON value fields;
   - the search field;
   - Quick Actions' query;
   - the section title dialog.

   Short fields have the same race. Fixing only the large ones would leave
   the rule broken in the small ones.
6. **Unchanged:**
   - RFC-088's input ledger: the page still reports before each input, and
     the commit gate still compares;
   - undo, as 0.18.0 E.1 defines it;
   - focus, by `focus.rs`'s rules.
7. **Input methods gain too.** Since no render writes during typing, no
   render writes during composition either.
8. **Not in this RFC: the cheap editor.** A field that does not send its
   whole text on every keystroke stays with the large-structures release.
   This RFC removes the write-back, which is the defect. It does not remove
   the cost of large text.

## 4. Non-goals

- Changing what a keystroke sends to Rust.
- Large structures and the cheap editor (ROADMAP, moved out of 0.19.0).

## 5. Validation

- **The failing case, before and after.** Task 031's runner, on the slow
  machine (one core, with busy loops), caret at the start of the text, at 40
  and 60 ms:
  - 0.18.0 loses and misplaces letters;
  - the fix loses none, and every letter is where it was typed.
- **The full matrix on the fix:**
  - delays 12, 20, 30, 40, 60 and 100 ms;
  - idle, slow, and a 0.5 MB and a 0.9 MB section;
  - caret at the start and at the end;
  - auto-repeat;
  - a synthetic multi-character insertion;
  - paste while typing;
  - plain file text and a JSON value.

  Everything must be zero, at every delay including 12 ms.
- Each external source (§3.2): the field shows the new text, and the caret is
  where that change puts it. Undo or redo with typing not yet applied keeps
  0.18.0's behaviour.
- RFC-088's tests and the history-key tests pass unchanged.
- Mutations:
  - `value:` restored on one field;
  - a draft writer that bypasses `show_text`;
  - `show_text` skipped when the text is equal.
- **Windows:** the same checks by machine on `windows-latest`, as a release
  gate (§11; the owner's hand step is withdrawn).

## 6. Acceptance criteria

1. No render writes a field's text while the user types in it.
2. Every external change goes through `show_text`, by a source test.
3. The matrix is zero in every cell.
4. `known-limitations.md` does not need an entry.

## 7. Release

0.17.0 and 0.18.0 carry this defect. Under the freeze's file-integrity
exception it is taken in now, ahead of 0.19.0's remaining items.

**Owner's decision, 2026-12-04: it ships as 0.18.1**, with 0.19.0 item 1 (the
licence notices, which is also a correction). Nothing else goes into 0.18.1.

## 8. Decisions on PR 1–3 (2026-12-04)

**Accepted and pushed** (`29321b3` … `42e32ae`). The defect is gone in every
case run:
- 89 of 89 cells right, against 66 wrong on 0.18.0;
- the short fields;
- Ctrl+S and Ctrl+Z followed by typing.

The 45-step comparison with 0.18.0 is identical. RFC-088's regressions still
hold. 0.17.0 is now measured as affected.

1. **A, the caret of a new field at the end: accepted.** It is 0.18.0's
   behaviour, found by the comparison, which is what the comparison was for.
2. **D, RFC-088's read-back writing the draft: accepted,** for the reason
   given: writing it back would be a write racing typing.
3. **E, the two guard tests: accepted.** The assertions are the same, and
   the ledger's own tests are unchanged.
4. **Running without the owner's screen** (a rootful Xwayland of its own)
   becomes **the GUI harness's default mode** in `scripts/gui/lib.sh`, not
   an option. The owner's session is never typed into again.

### 8.1 C: a write never replaces typing omriss has not received

§3.3 claimed that an external write never races typing, because what starts
it commits first. The report shows that this covers what *starts* a write,
not what happens after it starts. A key pressed after Ctrl+S, Ctrl+Z or a
click, but before the write reaches the page, would be overwritten. It was
not seen in 12 runs, but nothing forbids it. **This is closed by
construction, not by observed ordering.** It replaces §3.3, and B's "write,
then let the draft follow".

1. **Compare and write, in one script.** `show_text` carries the digest of
   the text omriss believes the field holds, and the field's generation
   (rule 3).
   - If the field still holds that text, the script writes, places the
     caret, and answers **Applied**.
   - Otherwise it writes nothing and answers **Changed**, with what the
     field holds.

   The page runs one script at a time, so no key can come between the
   compare and the write.
2. **What omriss does with Changed**, by kind of action:
   - **A commit's own write** (the separator at Ctrl+S, for example): the
     write is skipped. The typing stays in the field and is the draft's, and
     the next commit adds the separator again.
   - **Moving to other content** (a section, a value, Back, Forward,
     plain file text): the move stands. The late typing is **committed to
     the content it was typed into**, as an ordinary undoable edit. Then the
     new content is shown, with a fresh compare.
   - **Actions on history or structure** (undo, redo, reload, structural
     edits): **the action is reverted exactly** (each is one history step,
     and its inverse is exact). The typing stays where it was typed. The
     status says, in words, that the action did not run because typing
     arrived at the same moment, and that it can be pressed again. Nothing
     is lost, and history stays as the user made it.
3. **Every field has a generation**, written with it and raised by every
   Applied. The input reports carry it (RFC-088's ledger, unchanged in
   meaning). An input with an older generation is late typing for the
   field's previous owner, and is routed to it, never into the new draft.
   The script addresses **one field, by its identity**, never every
   `[data-draft-area]`.
4. **Proof, deterministic.** A test hook delays the write script, so that a
   key always lands between the decision and the write. Run it once for each
   class in rule 2, and once for each field kind. Nothing typed is lost, and
   each case ends as rule 2 says. The mutations:
   - the compare removed;
   - Changed treated as Applied;
   - an old-generation input taken into the new draft.

### 8.2 Also before 0.18.1

5. **Input methods without the owner's session.** Try a private `fcitx5`
   with Mozc, under its own D-Bus session (`dbus-run-session`), on the
   private display. It must touch nothing of the owner's session. If it
   cannot be done, say why. The owner's Windows step then also types
   Japanese with the input method, as the second half of the same minute.
6. **Cost at size, against 0.18.0:**
   - the keystroke at 1 MB;
   - an external write (open, undo, Back) at 1, 5 and 20 MB.

   A regression is reported, not accepted silently.
7. **The CHANGELOG wording is right:** honest, plain, and it tells users
   what to look for. It also has to be true of the late-typing case (rule 2).

## 9. Decisions on PR 4 (2026-12-05)

**Accepted and pushed** (`3403dac` … `5586405`):
- typing that arrives between omriss's decision and its write is never
  overwritten: 22 of 22 with a key injected, and 12 of 12 with writes
  delayed and real keys;
- 36 of 36 breaks caught.

Testing found two real defects of PR 4's own, both fixed before any push:
an answer lost when WebKit collected a finished script's channel, and a
refused edit showing the wrong place.

**The choices of §4 of the report:**
1. **Accepted as made:**
   - late input reaches its owner through the refused write's answer;
   - writes sent before the page answered are resolved together;
   - New and Open are taken back by restoring the old session whole;
   - a move whose late typing cannot be committed is taken back;
   - the classification of moves (preview, plain file text, the row presses
     that open a dialog);
   - an Undo taken back keeps the commit step it made for pending typing;
   - a save made in between is kept as what is on disk;
   - the input reports carry the field and generation.
2. **A leaving field made `readOnly` for one frame: accepted.** All typing in
   the field before the compare is kept. A key after it was typed once the
   move had taken effect in the page. It is the same as a key pressed on a
   view with no field, which goes nowhere in any application.
3. **A redo history that the action cleared does not come back when the
   action is taken back.** Accepted as a stated limit. No text is involved,
   it needs a key in a window of milliseconds, and the redo entries the user
   still had are reachable through the text they produced. It is recorded
   here, and "taken back exactly" is read as **exactly for the document,
   the session and the user's text**.
4. **A word still being composed, with a move pending (§5): accepted as a
   stated limit on Linux.** In the private fcitx5 with Mozc, the page sees
   no composition. The committed word arrives as one `input`, into the
   field it then belongs to. It is visible and undoable, and nothing is
   lost. **Windows' input method puts the composition into the page**, so it
   is the case that matters most, and it is unmeasured. The owner's Windows
   minute therefore gains a Japanese step:
   - start a word at the start of a section;
   - convert it, press Ctrl+S, and type on;
   - the text is whole and in place.
5. **Forward's extra 30 ms at size: accepted for 0.18.1.** Correctness comes
   first. The cause, likely the whole-text digest, goes to the
   large-structures RFC with the other costs measured here.

**Before 0.18.1, also (PR 5):** RFC-088's `READ_SCRIPT` and `DEADLINE_SCRIPT`
get the same acknowledgement as the write script. Today a lost answer fails
closed, but the user is then told their input did not arrive when it did.
That is a misleading message, so it is fixed in the same release as its
cause.

**Recorded, not in 0.18.1** (all also in 0.18.0):
- **Search at 1 MB:** a five-letter word costs about 40 s of processor time.
  Every hit becomes a row. This goes to the large-structures RFC.
- **A large text on screen** keeps the processor busy (36–60 ms every
  0.6 s). This goes to the large-structures RFC.
- **A row menu** focuses its node before its operation, and the view is not
  re-synced when the operation fails. This goes to 0.19.0, with RFC-078's
  Document Map work.
- `large-input.sh`'s single timeout at "1 MB, raw-limit": it is watched. A
  second occurrence is investigated.

## 10. PR 5 accepted (2026-12-05)

**Pushed** (`86236a9` … `958c0af`, and `a8ae607`'s line-ending fix to a PR 4
test).
- One `answer` mechanism serves all four scripts that answer.
- With every finished script collected at once, the false "has not reached
  omriss" is reproduced on the old build and gone on the new.
- 5 of 5 breaks are caught.

Recorded for 0.19.0: a read-back whose component leaves the screen before
its answer leaves one script waiting in the page. Its verdict was never
applied anyway. Read from the code, not observed.

## 11. The Windows checks are the machine's (owner, 2026-12-05)

The owner withdrew the Windows minute (§5, §9.4): "too many steps to me
which others could do … I don't have the time to build a Windows environment
and manually enter the keys each time it's released." The steps were asked
because the typing proofs ran only on Linux (WebKitGTK), while this fix
changes how text reaches the page in WebView2 too. That gap is closed by
machine, not by the owner.

**Decision.** Every Windows check in `RELEASE_CHECKLIST.md` that asks the
owner to type runs on GitHub's `windows-latest` instead, with real key
events into the release binary, and it gates the release:
1. **Fast typing** (§5's failing case): `Ctrl+Home` in a long section, a
   sentence at 12, 40 and 60 ms between keys, idle and with the app held to
   one busy core. Then Ctrl+S, close, reopen. The file is compared byte for
   byte.
2. **Japanese** (§9.4): the Microsoft Japanese input method on the runner. A
   word started at the start of a section, converted with Space, then Ctrl+S
   and more typing. The file is compared.
3. **Check J, Windows** (RFC-088): `big.md` and `normal.md`. The characters
   reach the file, and "has not reached omriss" never appears at 100 KB.
4. **Check H and step 22** (Japanese Windows starts omriss in Japanese), if
   the runner's display language can be set for a fresh launch.

**The proof that it can fail:** the same job on 0.18.0's binary must fail
step 1. If it does not, the load is not heavy enough, and the check proves
nothing yet.

**What the machine cannot do** is reported with the reason, and the
architect decides it. It does not return to the owner as a hand step. The
owner's part of a release is the authorisation and the Store submission.

0.18.1 is tagged after this check passes on the candidate. The check touches
no application code, so the binary stays the one already reviewed.

## 12. PR 6 accepted: the Windows checks run (2026-12-07)

**Pushed** (`11f4b93`, `8f83f3f`, `689b53d`). On `windows-latest`, on the
release binary:
- green on the candidate (`47661119471`, `47661122363`);
- red on 0.18.0's (`47661111815`, `47661114564`, `47661117236`). Typing at
  40 ms, idle, lost the sentence after one to three letters in 9 of 9 tries.
  **So the defect was real on Windows, and the fix is proven there.**

How it reads and types:
- Every key and the click that focuses a field is `SendInput`.
- The truth is the saved file's bytes.
- The page is read, never written, through WebView2's DevTools port. UI
  Automation sees nothing below WebView2's legacy window.

Decisions:
1. **Ctrl+S during a conversion is posted to the page's window**, not sent
   as a real key. The Microsoft input method takes a real Ctrl+S during a
   conversion as "cursor left", the same in a plain Edge page, so no program
   can deliver it. The posted S tests what RFC §9.4 is about: a save that
   arrives while a word is still being composed. 0.18.0 fails it; the caret
   jumps to the end. The checklist says it is posted, and why.
2. **The DevTools port answers only after the page has had a real click.**
   Every launch clicks first. The cause is unknown and recorded. If WebView2
   changes, the symptom is "the page could not be reached" in every step,
   which fails the job; it can never pass silently.
3. **The runner's WebView2 policy key** is written on the runner and removed
   after the run. The runner is disposable.
4. **The language item (check H, step 22) is `not-run`.** The runner image
   cannot give a fresh process a Japanese display language. It is tried on
   every run. Mapping the system's language tag to omriss's language stays
   with `locale.rs`'s unit tests. The system call itself is checked only by
   real use on a Japanese Windows. That is not a step for anyone.
5. **Lost runners:** `Get-Tree` now keeps only processes created after
   their parent, so a reused process id is never killed by mistake. 0 of 10
   lost since; watched.

The loaded runs pass on both binaries on this runner. They stay, for Task
031's slow machine; the idle 40 ms run is what tells the binaries apart.

## 13. PR 7 reviewed: round 2 (2026-12-08)

Commit `93570de` was reviewed and is **not yet accepted**. The read-back release is right: it was checked
against dioxus-desktop 0.7.9. `send` cannot panic, the word is sent once and after the answer, and an
early word is queued for the script. The row menu needs these changes.

1. **"Current node" is the node the menu pointed at**, as built. Refused operations get words, as built.
2. **If the focus is refused, the operation does not run.** `run_on_node` ignores `focus`'s error today,
   so "Move up" could succeed on the section the user was reading. On a refusal it stops, re-syncs, and
   says the section no longer exists.
3. **If the commit changed the outline, the operation stops.** Node ids are ordinal paths, so a commit
   that adds a heading can make the menu's id name another node. The status says so in the stale-section
   words.
4. **A row menu closes when the session's focus leaves its node.** Today it stays open on B while the user
   goes to A by Back, a breadcrumb or a card. That is the path where the old defect could be reached.
5. **The words are true when the cause is a heading under this one:** "This heading, or one under it, …"
   for the level limit and for the list-or-quote case. With RFC-078 §7.3 the Map no longer offers these
   moves, but the words must still be true when one is refused.
6. **A done operation clears a refusal's words** in the status line.
7. **Tests exercise `Before`:** a field is mounted, and a mutation that swaps `moving` and `editing` is
   caught. The "done" test's comment says what really happens (the join removes Two; the view is the
   outline). The CHANGELOG does not claim that the old unused message was ever shown.
8. **No Windows check, and no GUI step**, unless a refusal stays reachable after items 2–4 and RFC-078 §7.3.
   The dev team says which.

Order: RFC-078 round 2 first (item 5 uses its capability rule).
Handoff: `rfcs/handoffs/090-text-fields-the-page-owns-while-typing/task-breakdown-pr-plan.md` ("PR 7, round 2").

## 14. PR 7 round 2 reviewed: round 3 (2026-12-08)

`17b2dde` is **not yet accepted**. The refused focus, the menu closing, the words and the mounted-field tests
are right. But the §13.3 check guards the wrong moment.

1. **A node is found after a commit by where its heading is, not by its id.**
   - Ids are ordinal paths, and a commit of pending typing happens *before* every way to a node: a row click,
     opening a row menu, the tree's keys, a card.
   - Measured by reading: type `\n# Added\nx` in One, then click Two's `⋯`. The id that named Two now names
     Added, and the user acts on it.
   - **Decision:** the one way to a node (`open_node`, and what the row menu uses) records the target
     heading's start before the commit and maps it across the commit's replaced range. After the commit it
     takes the node whose heading starts there. If none does, it stops with the stale-section words.
   - The §13.3 shape check goes. Inside an open menu the pending typing is in the menu's own section, after
     its heading, so the id cannot change; the check only stopped valid operations, with false words.
2. **Tests start from states the app can reach:**
   - a menu on the focused node;
   - the click after typing a new heading, for a row, a menu and a card.
   - The two stop branches are run with a mounted field, so `Before` is exercised there too.
3. **Late typing after a commit that split a section** (plausible): if the field refuses the write, the text
   put back may still hold the part already committed as a new section, so the next commit writes it again.
   - Write the test first.
   - If it reproduces, the text put back is never what was already committed. Say how before building it if
     that is not simple; `commit_and_resync` may share the flaw.
4. **The menu's buttons are drawn from the document as it is**, not as it was when the menu opened. With
   RFC-078 §8.3 they come from the operation run on a copy, once per revision.
5. No GUI or Windows step: with RFC-078 §8.3 no refusal stays reachable from the Map.

Handoff: `rfcs/handoffs/090-text-fields-the-page-owns-while-typing/task-breakdown-pr-plan.md` ("PR 7, round 3"). After RFC-078 round 3.

## 15. PR 7 accepted; round 4 before the tag (2026-12-08)

**Accepted:** `93570de`, `17b2dde` and `055ec35`.
- A node is found after a commit by its heading's position.
- Every caller of `open_node` uses the node that was opened.
- `since` can only say "cannot say", never give a wrong place, across undo, redo and capacity.
- The tests start from reachable states.

**§14.3, decided: A, with C as its fallback.**
- **A:** the late keys are found as the difference between the committed text and the page's text (common
  prefix and suffix). Their offset is carried to the document with `map_offset_since`, and they are applied
  there as one ordinary undoable edit. A CRLF document maps through the newline mapping, with a test.
  Nothing already committed is written again.
- **C:** if the keys cannot be placed exactly (the mapping says "cannot say"), they are added at the end of
  the section the field shows. The status says: "Your last keys were added at the end of this section,
  because the place where you typed them had changed."
- The two ignored tests are un-ignored and pass.

**Round 4, before the 0.19.0 tag:**

1. **The ⋯ handler rebuilds the Map's tree** when it moves to the tracked node. Today it sets
   `map_root_sig` itself, so the effect sees no change and the rows keep the old outline. The test asserts
   the full list of rows.
2. **A plain-text commit records its edit aligned to line starts.** An inserted or deleted run that can
   slide left while the bytes match is moved to the earliest line start in that window.
   - Today typing `## Notes\n\ntext\n\n` before `## Next` records the insertion after `## N`, so Next's row
     opens Notes.
   - Deleting the section before Two gives a range that contains Two's heading, so it says "stale".
   - Both are tests.
3. **Back and Forward find their place the same way:** each history entry carries its heading's start and
   revision, and is mapped across the edits since. One that cannot be mapped is stale, as now.
4. **Every format whose nodes have a source start is tracked**, JSON included: its ids are ordinal paths
   too. The root keeps its id. If a format's nodes have no start, say which.
5. `data-focus-return` uses the node that was opened. `map_offset_since`'s doc comment does not claim to
   know another document's revisions, and its test says what it shows.

## 16. Round 4 accepted; round 5 before the tag (2026-12-09)

**Accepted:** `5305f46`, `c5019db`, `becdbf1`.
- Path A places only the late keys, byte-exact, as one undoable edit, CRLF included.
- The Map is rebuilt after ⋯.
- Back and Forward are mapped.
- JSON is tracked.
- The journal follows undo and redo, and can only say "cannot say", never a wrong place.

The dev team's questions:
- **confirmed:** the journal (1), narrower structural spans (2), sliding only runs that hold a line
  break (3), when A applies (4), "the section on screen after any move" (5), the changed test (7);
- **kept:** the defensive check whose mutant survived;
- (6) and (8) are below.

**Round 5, before the 0.19.0 tag:**

1. **C never writes what was already committed.** C applies only when the difference is **one inserted
   run** (no deletion, one place); then it appends exactly that run.
   - Anything else is not written: keys at both ends, a replacement, or a deletion that cannot be placed.
     Today, keys at both ends append the whole text, so the committed part appears twice.
   - The status says: "Your last keys could not be placed, because the place where you typed them had
     changed, so they were not made. Type them again." (en and ja). It replaces "not done" (answers (6)).
   - Tests: keys at both ends, a replacement, a Backspace across the split, keys on the `# Split` line.
     They start from a reachable state: a refused write after a commit, not a raw commit inside `page.run`.
2. **Back and Forward are not dropped after an action is taken back.** `place_late_keys` and the normal
   route return to the view's re-dated place, not to `checkpoint.place()` with its old revision.
3. **A JSON value is tracked by its own start**, with the insertion rule: an insertion at the byte moves the
   byte after it. Not by the byte before it: inserting `0, ` into `[1, 2]` today tracks the new element.
4. **A run slides to the nearest line start at or before where it was recorded**, not the earliest in its
   window. Today `new\n## B\n` added after `## A\n\n## B\n` slides onto the old `## B`, and B's place moves
   to the copy. Both §15.2 examples still slide to the line start they need. All three are tests.
5. **After a Move from the row menu, focus returns to the moved section's own ⋯**, by the node the
   operation leaves, not the pre-move id, which now names another row (answers (8)).

## 17. Round 5 accepted; round 6 before the tag (2026-12-09)

**Accepted:** `2a00112`, and `868e872` (serde 1.0.230; 1.0.229 was yanked and failed the audit on
`main`).
- Late keys with no place are appended only as one inserted run; otherwise they are not made, and the
  status says so.
- Back and Forward survive a taken-back action.
- JSON values are tracked by their own start.
- A run slides to the nearest line start.
- After a Move, focus goes to the moved section's own ⋯.

**Round 6, before the 0.19.0 tag:**

1. **After a Move, the writing area stays on the moved section.** This applies to all four moves, from
   the row menu and from the keys alike. This flaw is older than 0.19.0: the view keeps an ordinal id, so
   after "Move down" on A the user is looking at B. The dev team recommended this fix, and it is right.
   Core already says where the section went (`EditResult::section_start`).
2. **The design is not bent for a test.** The late keys after a heading on the last line with no line
   ending *can* be placed (they begin at the heading's line end), so they are placed. If no reachable state
   is left for C, C is tested at level 1 with a constructed state, and stays as a defence.
3. **A burst that was "not made" stays not made** for the rest of that burst. Later keys of it are not
   appended, and the status keeps "not made".

**Recorded, not built:** in a JSON document's plain file text, `[1, 2]` → `[10, 1, 2]` records the edit
inside the value, so Back, Forward or an open row can follow `10` for `1`. No text changes. It is rare.

## 18. Round 6 accepted; round 7 before the tag (2026-12-19)

**Accepted:** `c22cc74`.
- After a move, the view stays on the moved section.
- Late keys after a last-line heading are placed.
- A burst that was not made stays not made.
- C is now constructed in its tests, as decided: no reachable state is left for it, and it stays as a
  defence.

**Round 7, before the 0.19.0 tag (the dev team's recommendation, accepted):** Undo and Redo after a move
show the moved section.
- Since round 6, Undo after "Move up" on Beta shows Alpha.
- Core's history record keeps where the moved section started before and after, and Undo and Redo report
  both.
- **One rule for Move, Undo and Redo:** if the view is on that section, it stays on it.
- The four moves × Undo × Redo are tests, and the dev team's probe table becomes them.

## 19. Round 7 accepted; round 8 before the tag (2026-12-20)

**Accepted:** `fcce4db`, `225d0e7`. A view on the moved section stays on it through Move, Undo and Redo.

**Round 8, before the tag. The view follows its own section through every operation.** An independent
review found the case §18 left open, and the architect confirmed it in `structural.rs`
(`stay_on_the_section` returns when the view is not on the moved section). The view on any *other*
section is kept by its ordinal id, which after the operation may name another section:
- Alpha, Beta, Gamma: move Beta up, open Alpha, press Undo. The Writing Area silently shows Beta.
- With the view on Beta's child, Undo drops it to the Outline.
- The same class holds for the Undo of a delete, a split or a merge.

**Rule:** after every operation (an edit, a move, a level change, a delete, a split, a merge, and the Undo
and Redo of each), the view's section is found again **by where its heading starts**:
- the moved section, by the record's two starts (§18);
- every other section, by mapping its start through the change, as `track_node` does for the editor
  (`Document::map_offset_since`).

Only a section whose heading the change removed loses the view. It goes to the Outline, as today.

**Tests:**
- each of the four moves × Undo × Redo, with the view on the moved section, on a neighbour whose id
  changes, and on a child;
- the Undo of a delete, a split and a merge with the view on a later section;
- the test that claims "a view on another section is not touched" uses a section whose id *does* change;
- the "down, last" case tests what its name says;
- the GUI script for moves adds the neighbour case.

## 20. Round 8 accepted (2026-12-20)

**Accepted:** `3982c5c`, `eade02b`, `fe98070`, `b65d284`.
- The view follows its own section through every operation, by what each change kept (`Carried`), through
  the journal and the history, and Undo and Redo.
- Red on `75de365`, green on the head. 20 mutations caught.

**Answers to the report's questions:**
1. **Back after a move opens the section that was passed.** Accepted: it is the same rule as the view's,
   and it opens the section the entry named, where it used to open nothing. It goes into the CHANGELOG's
   RFC-090 line.
2. **One mechanism.** `stay_on_the_section` is removed now that the carried spans find the view, unless a
   test shows a case only it covers. If one does, that case is listed in the report.
3. **A heading rewritten whole cannot be found.** Recorded. No operation does that, and a future one must
   list what it keeps.

## 21. Round 9 accepted (2026-12-21)

**Accepted:** `f12a3de`, `7e445a7`. One mechanism follows the view.

Removing `stay_on_the_section` exposed a bug it had hidden: a view found again under another id was
taken for a lost one. The flag now means *lost*, and a test catches the mutation that survived.

**Before the tag:** `EditResult::section_from` is read by no code outside tests, so **it is removed**. A
public field that nothing reads misleads its next reader.

## 22. Round 10 accepted; one failure to explain before the tag (2026-12-21)

**Accepted:** `2d9454e`. `EditResult::section_from` is gone, and the tests read what the user sees.

**Before the tag: `regress-late-typing.sh reload` fails 3–4 times in 12 runs**, on this head and on the one
before.
- The file holds `zwQ` where `zw` then `Q` on its own line is expected. The late key landed where the caret
  was before Ctrl+End, not after it.
- That is a typed character in the wrong place, the fault this RFC exists to prevent. At a quarter of runs
  it is not a flake to leave; until it is explained it may be a product fault.
- One plausible cause is in the product: the place a late key is put is taken from a caret omriss
  remembered before Ctrl+End's selection change arrived (the user presses Ctrl+End and then Ctrl+S
  quickly, then types while the conflict dialog is open). The dev team's AT-SPI trace never caught a
  failing run, and it reads the page's caret, not the one omriss uses.

**What is done:**
1. **The inject build logs, in the page, with times:** every keydown, every `selectionchange` and the
   field's selection, and **the place omriss decides for each late key**.
   - Runs repeat until a failure is caught; the logs of the failing runs are kept.
2. **The log decides which it is:**
   - **If omriss placed the key at a stale caret,** the place is taken from the field's selection as it
     is when the key is placed. A level-2 test is added: Ctrl+End and the save with no wait between, then
     a late key; it fails on today's code.
   - **If Ctrl+End never reached the page,** the harness waits until the page reports the caret at the end
     before it goes on, and the report says why the product is not at fault.
3. **The gate is 0 failures in 40 runs** of `reload` after the fix, and the full sweep 3 of 3.

## 23. The `reload` failure explained; round 11 accepted (2026-12-22)

**Accepted:** `342770f` … `2e06c8e`. No product code changed: the harness, and one test (RFC-079 §12).

**What the page's log showed: two causes, neither in omriss.**
- **A (`zwQ`, 5 of 5 caught):** a Ctrl+End the harness sent reached the page with `ctrlKey` set, and no
  handler in omriss took it. The engine did not move the caret, so no `selectionchange` came. The late key
  went where the field's caret really was. **omriss did not place it at a stale caret.**
- **B (the timeouts):** a save holds the window through its `fsync`, measured at up to 2 s on this disk. The
  harness changed the file before omriss's rename, so the rename wrote over the change.

Each is reproduced on demand by a build made for it (`--drop-ctrl-end`, `--slow-save 2000`): **6 of 6 red
before the fix, 12 of 12 green after.** The gate: **`reload` 40 of 40**, and the full suite 3 of 3.

**Decided:**
1. **The Preview's surviving mutation is equivalent**, and it stays as it is: the renderer makes no string
   of only white space.
2. **Every engine chord the harness sends is checked for its effect**, everywhere: Ctrl+A, Ctrl+End,
   Ctrl+Home. A test that goes on after a key that did nothing misleads. It is in `gui_key` for those
   chords, **after the tag**, as the first harness item of 0.20.0. The release run uses this script, which
   already checks them.
3. **A lead for Sticky Keys (RFC-081 §12.3):** the harness holds Ctrl as an XKB lock, as Sticky Keys holds
   it as a latch. The page saw `ctrlKey`, and the engine still now and then did not act on Ctrl+End or
   Ctrl+A. If that is WebKitGTK reading the modifiers another way, a Sticky Keys user could meet it.
   Recorded with the study, unverified.
4. **The window is held during a save,** up to 2 s on an ordinary desktop disk: no key is lost, but the
   window does not draw. A reader may take a frozen window for a hang. It goes to **0.20.0 as a design
   item**: the durable write (RFC-068) off the window's thread, with the draft and the saved text kept one
   pair. It is not for 0.19.0. The risk of changing the save path now outweighs an occasional pause that
   loses nothing.

## 24. 0.20.0 item 1 accepted: every engine chord checked (2026-12-29)

**Accepted:** `43f69a1` (review 144). This changes only the harness. `gui_key`
reads the effect of Ctrl+A, Ctrl+End and Ctrl+Home through the page's
accessibility tree, and aborts at the key, naming the chord.
- Red proof: the `--drop-ctrl-end` build fails at the chord.
- The full suite, 22 scripts, was green on two runs.

The check found what it exists to find. In one loaded run, three scripts
stopped at a chord that the engine had taken without acting (§22,
decision 3). Before this change they went on.

**Decided (the dev team's question):**
- A script whose **subject is a chord** (`regress-chords.sh`) stays strict.
  One miss is a red.
- A script whose subject is **something else** sends its chords with
  `gui_key_retry`. It presses again until the effect is there, at most three
  presses, and logs every miss. The step after the chord then always starts
  from a state that has been checked, and no miss is hidden.
- `gui_key` itself never retries.
- **Every suite run prints how many chord misses it met**, script by script.
  That count is the evidence that §22's lead for Sticky Keys (RFC-081 §12.3)
  needs, and nobody has it today.

Ordered as item 1b. It does not hold the tag.

### 24.1 Item 1b accepted; `late-delay`'s `reload` case to be explained (2026-12-29)

**Accepted:** `0ecf3bc` (review 147).
- `gui_key_retry 3` is used where the chord is not the subject, and every
  miss is logged.
- `regress-chords.sh` is strict.
- `check-chord-policy.sh` holds the rule: it was red on the old tree (9
  lines) and is green now.
- `run-suite.sh` prints each script's chords pressed and missed.

The first count was 0 misses in 50 presses.

**One red, and it is not the harness's:** `late-delay`'s `reload` case. The
caret stops one short of the end (10 of 11) and stays there. That is a
state, not a lost key, so pressing again does not help. The scripts from
before this change stop there too.
- It was red in all three runs here, under load.
- It was green in two of three runs on 2026-12-22.

It touches late typing and a reload, so it is near file integrity.
**Ordered as an investigation, and it holds the tag** until it is
explained:
- whose state is it: the page's, the engine's, or omriss's;
- does it happen with RFC-093's save, and without it.

### 24.2 The `reload` caret explained, as far as it can be; the tag is released (2026-12-29)

The investigation (review 150) compared a failing run and a passing run
of the same build, key by key:
- the field's state, the events before the key, and omriss's handler were
  the same in both;
- the handler declined Ctrl+End (`defaultPrevented=false`) in both;
- **the engine's default action, moving the caret to the end, happened in
  one and not in the other.**

No text was lost or misplaced: the case aborts at the key, and nothing is
typed after it. 62 runs of the head build: 3 failed, all inside one
three-minute window. 0 failed in 59 runs after it, quiet or loaded (load
25–57). A bare WebKitGTK page with no omriss missed none of 150 keys.

**Decided:**
- **It is not omriss's defect, and the tag is no longer held by it.** What
  cannot be named is which layer below the page failed: WebKitGTK, GTK, or
  the private Xwayland's modifier state.
- **The next failure carries its own evidence (item 1c).** When
  `gui_key_retry` gives up, the failure message includes:
  - the page's last 20 log lines;
  - the XKB base, latched and locked modifiers;
  - which window the X server and the compositor say has focus.
  
  Only the record of the failure changes; nothing is retried more.
- **A lead, recorded:** the failing window began when a terminal opened on
  the owner's desktop. If the private Xwayland's window lost the
  compositor's focus, a GTK window that is not active may not run editing
  commands for keys that still reach it. The focus line in the evidence
  will confirm or rule this out. It joins the Sticky Keys lead (§23,
  decision 3).

### 24.3 Item 1c accepted (2026-12-29)

**Accepted:** `83a5e4d` (review 153). When a chord fails, by `gui_key` or by
`gui_key_retry`, the failure carries:
- the page's last 20 `LATELOG` lines;
- the private X server's XKB state;
- the focus, as both the X server and the compositor see it.

`--drop-every-ctrl-end` shows the message, and `check-chord-policy.sh`
requires it in both aborts.

**Its first outing, recorded as a lead, not a finding.** In one of three
provoked failures the private X server's **base** modifiers held Mod4.
That is not the harness's locked Ctrl. In all three, the compositor's
focus was the owner's terminal, while the X server's focus was omriss's
window. So the owner's own keyboard can reach the private X server while
another window has the compositor's focus. That fits §24.2's focus lead.
The next real failure will show whether it is the cause.
