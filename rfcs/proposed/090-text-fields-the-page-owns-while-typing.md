# RFC-090: Text Fields the Page Owns While the User Types

**Project:** omriss — Omriss Editor
**Milestone:** file integrity, taken in under the 0.19.0 freeze's exception (owner's rule); shipped as 0.18.1 if the owner chooses (§7)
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
- **Windows:** the owner types quickly into a section at the start of its
  text, once, in the next Windows run.

## 6. Acceptance criteria

1. No render writes a field's text while the user types in it.
2. Every external change goes through `show_text`, by a source test.
3. The matrix is zero in every cell.
4. `known-limitations.md` does not need an entry.

## 7. Release

0.17.0 and 0.18.0 carry this defect. Under the freeze's file-integrity
exception it is taken in now, ahead of 0.19.0's remaining items.

**Whether it ships as 0.18.1** (with 0.19.0 item 1, the licence notices,
which is also a correction) **or waits for 0.19.0 is the owner's decision.**
