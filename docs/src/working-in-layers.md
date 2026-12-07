# Working in Layers

## The Document Map is the map

The Document Map lists the sections in your file. It is the place to select,
add, move, join, or delete sections.

### Hiding the map

When you want only the text, choose **« Hide** at the top of the Document Map (or
**Hide Document Map** in Quick Actions, **Ctrl+P**). The Writing Area takes the
room, its column staying a readable width on a wide window. A narrow **» Map**
strip stays at the left edge; click anywhere on it to bring the map back. Omriss
remembers your choice.

Only the map is hidden: the header and the status bar stay, so Save, Undo and
the unsaved-changes notice are where they were. You can still move through the
document with the breadcrumb, the section links, Search and Quick Actions. To
add, move, join or delete sections, show the map again. When a file's structure
cannot be shown (a broken JSON file, say), the reason, which the map normally
gives, is shown above the plain file text while the map is hidden.

## The Writing Area is the work surface

Focusing a section shows:

- the **breadcrumb** path from the document root — click any crumb to jump up;
- the section **text** in an editor (the text excludes subsections, so a
  parent's text and its children never blur together);
- **smaller section links** — click to descend one more layer.

Structure controls stay in the Document Map. The Writing Area is only for the
selected section's text, preview, and save feedback.

## Back and forward

Focus navigation keeps browser-style history. **Back** returns to where you
were; **Forward** retraces. Jumping somewhere new starts a fresh branch.

If an edit removes a section you had visited, dead history entries are
dropped automatically and the view falls back to the Document Map.

## Searching

Click **Search** in the header, or press **Ctrl+F**, to open the search panel.
It closes when you open, create or reload a document, and keeps your last search
for the next time.
Search runs case-insensitively across either the focused section and what is
under it, or the whole document. Selecting a result applies any valid pending
draft first, then navigates directly to the matching section.

Search covers section **text and headings**. A result that matched a heading's
title says **Heading** and opens that section; one that matched text says nothing
and opens the section it is in. A section whose heading and body both match gives
two results, the heading first.

In a JSON file the same panel searches the text of each value (decoded, so
`café` finds `"caf\u00e9"`) and each **key**. A key result says **Key**; a result
is labelled with its path, for example `Document › nested › deep`, and selecting
it opens that value. The positional labels of a list's members ("Item 3") are
made up by omriss, not in your file, so they are not searched.

## Preview

Press **Ctrl+Shift+P** (or the **Preview** button in the editor) to see
the focused section body rendered as HTML. The view is read-only — switching
back to edit mode restores the textarea with the draft unchanged.

### Images that live on another computer

A Markdown document can show an image from a web address
(`![diagram](https://example.com/diagram.png)`). Loading it tells that server your
address and that you opened the document, so the preview does not load it until you
say so. A remote image is shown as a box that says **Remote image not loaded**, with
its description and its address as text, and a notice at the top of the preview says
how many are waiting. Press **Load remote images** and the document is shown as
written.

Your choice belongs to the document you have open, for this session only: opening a
document again starts with remote images waiting, and nothing about it is saved.
Links are not affected: opening a link is something you do on purpose.
