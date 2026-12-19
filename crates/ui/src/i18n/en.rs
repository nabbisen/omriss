//! English catalog — the fallback locale (RFC-043).
//!
//! Entries MUST stay sorted by key and unique; `i18n_tests` enforces both.
pub(super) static CATALOG: &[(&str, &str)] = &[
    ("aria.breadcrumb", "Section path"),
    ("aria.document_map", "Document Map"),
    ("aria.editor", "Edit section text"),
    ("aria.outline", "Document outline"),
    ("aria.status_bar", "Status bar"),
    ("aria.toolbar", "Toolbar"),
    ("breadcrumb.collapsed", "Collapsed sections"),
    ("breadcrumb.root", "Document"),
    (
        "capability.disabled.experimental_format",
        "This format is still being tested.",
    ),
    (
        "capability.disabled.external_change_conflict",
        "This file changed on disk. Reload before editing.",
    ),
    (
        "capability.disabled.level_limit",
        "This heading, or one under it, can't go further that way: headings run from level 1 to level 6.",
    ),
    (
        "capability.disabled.list_or_quote",
        "This heading, or one under it, is inside a list or a quote, where omriss does not make this change. To change it, edit it in the plain file text.",
    ),
    (
        "capability.disabled.no_parent",
        "Already at the outer level.",
    ),
    (
        "capability.disabled.no_sibling",
        "Nothing to swap with here.",
    ),
    (
        "capability.disabled.read_only_format",
        "This file can be viewed, not edited yet.",
    ),
    (
        "capability.disabled.reads_differently",
        "This change would make omriss read part of your document differently, so it is not offered.",
    ),
    ("capability.disabled.root_node", "This is the top level."),
    (
        "capability.disabled.setext_two_levels",
        "Headings underlined with === or --- have only two levels. Going further would rewrite this heading in # style, so omriss leaves it as you wrote it. To change it, edit it in the plain file text.",
    ),
    (
        "capability.disabled.unsafe_preservation",
        "Editing this could change other parts of the file.",
    ),
    (
        "capability.disabled.unsupported_for_format",
        "This action is not available for this file type.",
    ),
    ("dialog.close", "Close"),
    (
        "dialog.confirm_delete.body",
        "Delete this section and all its child sections? This cannot be undone without Undo.",
    ),
    ("dialog.confirm_delete.cancel", "Cancel"),
    ("dialog.confirm_delete.confirm", "Delete"),
    ("dialog.confirm_delete.title", "Delete Section?"),
    ("dialog.discard.body", "Discard unsaved changes?"),
    ("dialog.discard.cancel", "Cancel"),
    ("dialog.discard.confirm", "Discard"),
    ("dialog.discard.title", "Unsaved changes"),
    (
        "dialog.ext_modified.body",
        "Another program changed this file (or removed it) after omriss last read or saved it. Overwrite replaces the file with your document. Reload from disk replaces your document with the file as it is now; Ctrl+Z brings your unsaved text back.",
    ),
    ("dialog.ext_modified.cancel", "Cancel"),
    ("dialog.ext_modified.overwrite", "Overwrite"),
    ("dialog.ext_modified.reload", "Reload from disk"),
    ("dialog.ext_modified.save_as", "Save As\u{2026}"),
    ("dialog.ext_modified.title", "File Changed on Disk"),
    ("dialog.filter.all_supported", "All supported"),
    ("dialog.section_title.add.confirm", "Add"),
    ("dialog.section_title.add_after.title", "Add Section After"),
    (
        "dialog.section_title.add_inside.title",
        "Add Section Inside",
    ),
    (
        "dialog.section_title.add_top_level.title",
        "Add Top-Level Section",
    ),
    ("dialog.section_title.cancel", "Cancel"),
    ("dialog.section_title.placeholder", "Section title\u{2026}"),
    ("dialog.section_title.rename.confirm", "Rename"),
    ("dialog.section_title.rename.title", "Rename Section"),
    (
        "dialog.settings.intro",
        "What you choose here is used and saved at once.",
    ),
    ("dialog.split.cancel", "Cancel"),
    ("dialog.split.confirm", "Add"),
    ("dialog.split.placeholder", "New section title\u{2026}"),
    ("dialog.split.title", "Add Child Section"),
    ("dialog.unsaved.body", "You have unsaved changes."),
    ("dialog.unsaved.cancel", "Cancel"),
    ("dialog.unsaved.discard", "Leave without saving"),
    ("dialog.unsaved.save", "Save"),
    ("dialog.unsaved.title", "Unsaved Changes"),
    ("document_map.action.add_after", "Add section after"),
    ("document_map.action.add_after_short", "After"),
    ("document_map.action.add_inside", "Add section inside"),
    ("document_map.action.add_inside_short", "Inside"),
    ("document_map.action.add_top_level", "Add top-level section"),
    ("document_map.action.delete", "Delete"),
    (
        "document_map.action.join_with_previous",
        "Merge into previous section content",
    ),
    (
        "document_map.action.join_with_previous.title",
        "Remove this section heading marker and keep its title and body in the previous section content",
    ),
    ("document_map.action.move_down", "Move down"),
    (
        "document_map.action.move_inside_previous",
        "Move inside previous section",
    ),
    (
        "document_map.action.move_out_one_level",
        "Move out one level",
    ),
    ("document_map.action.move_up", "Move up"),
    ("document_map.action.rename", "Rename"),
    (
        "document_map.action.show_plain_text",
        "Show plain file text",
    ),
    ("document_map.actions", "Section actions"),
    ("document_map.add_top_level", "Top"),
    ("document_map.create_actions", "Add section"),
    (
        "document_map.empty",
        "No sections yet — the whole document is one layer.",
    ),
    ("document_map.hide_short", "Hide"),
    (
        "document_map.no_headings_hint",
        "Add headings with # to begin organizing.",
    ),
    (
        "document_map.no_members",
        "This JSON has no keys or items to show.",
    ),
    (
        "document_map.plain_text",
        "This file has no structure to show. You can view and edit its text in Plain file text.",
    ),
    (
        "document_map.plain_text_view_only",
        "This file has no structure to show. You can view its text in Plain file text; it is too large to edit there.",
    ),
    ("document_map.strip", "Map"),
    ("document_map.title", "Document Map"),
    (
        "document_map.too_large_editable",
        "This file has more than {limit} items, too many to show as a structure. You can view and edit its text in Plain file text.",
    ),
    (
        "document_map.too_large_view_only",
        "This file has more than {limit} items, too many to show as a structure. You can view its text in Plain file text; it is too large to edit there.",
    ),
    (
        "document_map.unreadable",
        "This file could not be read as {format}, so its structure cannot be shown. You can view and edit its text in Plain file text. When it is valid {format}, its structure is shown.",
    ),
    (
        "document_map.unreadable_view_only",
        "This file could not be read as {format}, so its structure cannot be shown. You can view its text in Plain file text; it is too large to edit there. When it is valid {format}, its structure is shown.",
    ),
    (
        "document_map.unsupported_format",
        "omriss cannot show the structure of {format} files yet. You can view and edit its text in Plain file text.",
    ),
    (
        "document_map.unsupported_format_view_only",
        "omriss cannot show the structure of {format} files yet. You can view its text in Plain file text; it is too large to edit there.",
    ),
    (
        "editor.body.placeholder",
        "Write the body of this section\u{2026}",
    ),
    ("editor.preview", "Preview"),
    ("editor.source", "Source"),
    (
        "error.dialog.did_not_open.open",
        "The file dialog could not open, so no file was opened.",
    ),
    (
        "error.dialog.did_not_open.open_linux",
        "The file dialog could not open, so no file was opened. omriss needs your desktop's file-chooser portal, or zenity, to show it. You can also open a file by giving its path to omriss.",
    ),
    (
        "error.dialog.did_not_open.save",
        "The file dialog could not open, so nothing was saved. Your text is still here.",
    ),
    (
        "error.dialog.did_not_open.save_linux",
        "The file dialog could not open, so nothing was saved. Your text is still here. omriss needs your desktop's file-chooser portal, or zenity, to show it. You can also open a file by giving its path to omriss.",
    ),
    (
        "error.input_not_received",
        "Your latest typing has not reached omriss, so nothing was saved. Copy the text in the box (Ctrl+A, Ctrl+C).",
    ),
    (
        "error.open.command_line_option",
        "omriss takes a file path and no options. Start it with a file path, or with nothing.",
    ),
    (
        "error.open.internal",
        "omriss could not prepare this file for editing. Nothing was changed. Please report this problem, and keep the file.",
    ),
    (
        "error.open.io.general",
        "omriss could not read this file. Check that other programs can open it, then try again.",
    ),
    (
        "error.open.io.is_a_directory",
        "This is a folder, not a file. Choose a file to open.",
    ),
    (
        "error.open.io.permission_denied",
        "omriss does not have permission to read this file. Check the file's permissions, or choose another file.",
    ),
    (
        "error.open.not_found",
        "There is no file at {path}. It may have been moved or renamed. Use Open to choose it again.",
    ),
    (
        "error.open.not_utf8",
        "This file is not UTF-8 text, so omriss cannot open it safely. Save it as a UTF-8 text file in the program that made it, then open it again.",
    ),
    (
        "error.open.too_large",
        "This file is larger than {limit}, the largest omriss opens safely. It was not changed. Open it in a program made for large files.",
    ),
    ("error.open_failed", "This file could not be opened."),
    (
        "error.save.folder_missing",
        "The folder this file was in no longer exists. Your writing is safe — try Save As.",
    ),
    (
        "error.save.permission_denied",
        "You do not have permission to save here. Your writing is safe — try Save As.",
    ),
    (
        "error.save.read_only",
        "This location is read-only. Your writing is safe — try Save As.",
    ),
    (
        "error.save.storage_full",
        "The disk is full. Your writing is safe — free some space, or try Save As.",
    ),
    (
        "error.save_failed",
        "We couldn't save here. Your writing is safe — try Save As.",
    ),
    (
        "error.stale_edit",
        "The document changed; your edit was not applied.",
    ),
    (
        "error.struct.cannot_move_into_descendant",
        "Cannot move a section into its own descendant.",
    ),
    (
        "error.struct.inside_block",
        "Nothing was added: a heading here would fall inside a code block, comment or HTML block.",
    ),
    (
        "error.struct.invalid_level",
        "This section can't move any deeper.",
    ),
    (
        "error.struct.level_limit",
        "This heading, or one under it, can't go further that way: headings run from level 1 to level 6.",
    ),
    (
        "error.struct.no_sibling",
        "There's no nearby section to merge into.",
    ),
    (
        "error.struct.not_done",
        "That change was not made. Your document is as it was.",
    ),
    (
        "error.struct.reads_differently",
        "That change would make omriss read part of your document differently, so it was not made. Your document is as it was.",
    ),
    (
        "error.struct.stale_node",
        "Section no longer exists. The view will refresh.",
    ),
    (
        "error.struct.unsupported_style",
        "This heading, or one under it, is inside a list or a quote, where omriss does not make this change. To change it, edit it in the plain file text.",
    ),
    ("focus.children", "Subsections"),
    ("focus.empty_body", "This section has no body yet."),
    (
        "focused_content.empty_section_hint",
        "Start writing here, or use the Document Map to add smaller sections.",
    ),
    (
        "focused_content.json.empty_value_hint",
        "This is empty. Use Show plain file text to change its type.",
    ),
    (
        "focused_content.json.error.invalid_number",
        "This number is not valid yet.",
    ),
    (
        "focused_content.json.error.invalid_raw_value",
        "This text does not look like valid JSON yet.",
    ),
    (
        "focused_content.json.error.unsafe_change",
        "This change could not be made safely.",
    ),
    (
        "focused_content.json.error.unsupported_change",
        "This JSON change is not supported yet.",
    ),
    (
        "focused_content.json.group_hint",
        "Use the Document Map to choose an item.",
    ),
    ("focused_content.json.item_count_label", "Items"),
    ("focused_content.json.kind.empty", "Empty"),
    ("focused_content.json.kind.number", "Number"),
    ("focused_content.json.kind.onoff", "On/Off"),
    ("focused_content.json.kind.text", "Text"),
    ("focused_content.json.list_member", "Item {number}"),
    ("focused_content.json.onoff.off", "Off"),
    ("focused_content.json.onoff.on", "On"),
    ("focused_content.json.raw_text_label", "Raw text"),
    (
        "focused_content.json.show_as_text",
        "Show this part as text",
    ),
    ("focused_content.title", "Writing Area"),
    (
        "keyboard.overview.hint",
        "\u{2191}/\u{2193} select  \u{00b7}  Enter zoom in  \u{00b7}  Esc return",
    ),
    ("menu.file.new", "New"),
    ("menu.file.open", "Open\u{2026}"),
    ("menu.file.save", "Save"),
    ("menu.file.save_as", "Save As\u{2026}"),
    ("menu.help", "Help"),
    ("menu.help.about", "About Omriss"),
    ("menu.language", "Language"),
    ("menu.settings", "Settings"),
    ("nav.back", "Back"),
    ("nav.first_child", "First Child"),
    ("nav.forward", "Forward"),
    ("nav.next_sibling", "Next"),
    ("nav.parent", "Parent"),
    ("nav.prev_sibling", "Previous"),
    (
        "nav.stale_section",
        "Previous section no longer exists — navigated to nearest ancestor.",
    ),
    ("nav.up", "Up one level"),
    (
        "outline.empty",
        "No sections yet — the whole document is one layer.",
    ),
    (
        "outline.no-headings.hint",
        "Add headings with # to begin organizing.",
    ),
    ("outline.title", "Outline"),
    ("overview.card.items", "{count} items"),
    ("overview.card.items_one", "1 item"),
    ("overview.card.subsections", "{count} subsections"),
    ("overview.card.subsections_one", "1 subsection"),
    ("palette.no_results", "No matching commands."),
    ("palette.placeholder", "Search actions\u{2026}"),
    ("palette.title", "Quick Actions"),
    ("preview.remote.label", "Remote image not loaded"),
    ("preview.remote.load", "Load remote images"),
    (
        "preview.remote.loaded",
        "Remote images are loaded for this document.",
    ),
    (
        "preview.remote.notice",
        "This preview has {count} remote images that were not loaded, so no one can tell you opened it.",
    ),
    (
        "preview.remote.notice_one",
        "This preview has 1 remote image that was not loaded, so no one can tell you opened it.",
    ),
    ("raw.back", "Back to editor"),
    ("raw.edit", "Edit"),
    (
        "raw.editing_notice",
        "Editing the file text. Changes apply when you save, leave this view, or click away. Ctrl+Z undoes them.",
    ),
    ("raw.editor_label", "Edit the file text"),
    (
        "raw.readonly_notice",
        "Read-only. Choose Edit to change the file text.",
    ),
    ("raw.source_label", "Plain file text, read-only"),
    ("raw.stop_editing", "Stop editing"),
    ("raw.title", "Plain File Text"),
    (
        "raw.too_large_to_edit",
        "This text is larger than {limit}, too large to edit here. It is shown read-only, and the file is not changed.",
    ),
    ("search.close", "Close"),
    ("search.kind.heading", "Heading"),
    ("search.kind.key", "Key"),
    ("search.no_results", "No results."),
    ("search.placeholder", "Search\u{2026}"),
    ("search.results", "Results"),
    ("search.scope.document", "Whole Document"),
    ("search.scope.section", "Current Section"),
    ("search.title", "Search"),
    (
        "search.unavailable",
        "Search is available after opening a document.",
    ),
    ("settings.changed", "{count} changed"),
    ("settings.changed.label", "{count} changed from the default"),
    (
        "settings.language.computer",
        "Same as my computer (currently: {language})",
    ),
    (
        "settings.name.disclosures",
        "which parts of the Settings window are open",
    ),
    (
        "settings.name.document_map",
        "whether the Document Map is shown",
    ),
    ("settings.name.font_size", "text size"),
    ("settings.name.language", "the language"),
    ("settings.name.line_wrap", "line wrapping"),
    ("settings.name.recent_files", "the recent files list"),
    (
        "settings.name.remember_recent",
        "whether recent files are remembered",
    ),
    (
        "settings.name.some_recent_files",
        "some entries of the recent files list",
    ),
    (
        "settings.notice.cannot_save",
        "Your settings could not be saved: {why}. What you change now is used until you close omriss, and omriss will try again the next time a setting changes.",
    ),
    ("settings.notice.dismiss", "Dismiss"),
    (
        "settings.notice.read_again",
        "omriss can read your settings file again and saved your change to it. The other settings in it are kept and are used the next time omriss starts.",
    ),
    (
        "settings.notice.repaired",
        "Some of your settings could not be read: {names}. omriss is not using them, and keeps them in your settings file as they are until you change them in omriss. Your other settings are used as they are.",
    ),
    (
        "settings.notice.unreadable_kept",
        "Your settings file could not be read, so omriss is using its starting settings. The old file is kept as {backup}.",
    ),
    (
        "settings.notice.unreadable_left",
        "Your settings file {file} could not be read, so omriss left it as it is and is using its starting settings. What you change is used now and saved when omriss can read the file again.",
    ),
    (
        "settings.notice.unreadable_left_later",
        "Your settings file {file} could not be read, so omriss left it as it is. What you change is used now and saved when omriss can read the file again.",
    ),
    (
        "settings.notice.unreadable_not_moved",
        "Your settings file {file} could not be read, and omriss could not set it aside, so omriss left it as it is and is using its starting settings. What you change is used now and saved when omriss can set the file aside.",
    ),
    (
        "settings.notice.unreadable_not_moved_later",
        "Your settings file {file} could not be read, and omriss could not set it aside, so omriss left it as it is. What you change is used now and saved when omriss can set the file aside.",
    ),
    (
        "settings.notice.unreadable_set_aside",
        "Your settings file could not be read, so omriss set it aside. The old file is kept as {backup}.",
    ),
    ("settings.off", "Off"),
    ("settings.on", "On"),
    ("settings.recent.clear", "Clear the list"),
    (
        "settings.recent.clear_ask_many",
        "omriss will forget {count} files. The files themselves are not touched.",
    ),
    (
        "settings.recent.clear_ask_one",
        "omriss will forget 1 file. The file itself is not touched.",
    ),
    ("settings.recent.cleared", "The list was cleared."),
    (
        "settings.recent.count_many",
        "{count} files are in the list.",
    ),
    ("settings.recent.count_one", "1 file is in the list."),
    ("settings.recent.empty", "The list is empty."),
    (
        "settings.recent.help",
        "The list is kept on this computer, in your settings file, as the paths of the files. While this is off, omriss does not write a list.",
    ),
    ("settings.recent.keep", "Keep the list"),
    (
        "settings.recent.off_ask_many",
        "Turning this off also clears the list: omriss will forget {count} files. The files themselves are not touched.",
    ),
    (
        "settings.recent.off_ask_one",
        "Turning this off also clears the list: omriss will forget 1 file. The file itself is not touched.",
    ),
    ("settings.recent.off_no", "Keep remembering"),
    ("settings.recent.off_yes", "Turn off and clear the list"),
    ("settings.recent.remember", "Remember recently opened files"),
    ("settings.recent.title", "Recent files"),
    (
        "settings.recent.turned_off",
        "Recent files are no longer remembered, and the list was cleared.",
    ),
    ("settings.reset", "Reset to defaults"),
    ("settings.reset.ask", "These settings will change:"),
    ("settings.reset.done", "The settings were reset."),
    (
        "settings.reset.language",
        "Language: the same as my computer",
    ),
    ("settings.reset.no", "Keep my settings"),
    (
        "settings.reset.nothing",
        "Every setting here is at its default.",
    ),
    (
        "settings.reset.recent_kept",
        "Your list of recent files is not cleared.",
    ),
    ("settings.reset.remember", "Recent files: remembered"),
    ("settings.reset.wrap", "Line wrapping: on"),
    ("settings.reset.yes", "Reset these settings"),
    ("settings.undo", "Undo"),
    (
        "settings.why.no_folder",
        "this computer has no folder for settings",
    ),
    (
        "settings.why.not_allowed",
        "omriss is not allowed to write in its settings folder",
    ),
    (
        "settings.why.other",
        "the computer would not write the file",
    ),
    ("settings.why.storage_full", "the disk is full"),
    (
        "settings.wrap.help",
        "On: a long line continues on the next line. Off: a long line stays on one line, and you scroll sideways to read it.",
    ),
    ("settings.wrap.title", "Line wrapping"),
    ("settings.wrap.wrap", "Wrap long lines"),
    (
        "stats.message.sections",
        "{words} words \u{b7} {count} sections",
    ),
    (
        "stats.message.sections_focused",
        "{focused} words (section) / {words} words \u{b7} {count} sections",
    ),
    (
        "stats.message.values",
        "{words} words \u{b7} {count} values",
    ),
    (
        "stats.message.values_focused",
        "{focused} words (selected) / {words} words \u{b7} {count} values",
    ),
    ("stats.sections", "sections"),
    ("stats.words", "words"),
    (
        "status.action_not_run",
        "Not done: typing arrived at the same moment. Your typing is kept. You can do it again.",
    ),
    ("status.crlf", "CRLF"),
    (
        "status.input_recovered",
        "Your latest typing had not reached omriss; it has now been recovered. Please repeat your last action.",
    ),
    (
        "status.late_keys_at_end",
        "Your last keys were added at the end of this section, because the place where you typed them had changed.",
    ),
    (
        "status.late_keys_not_made",
        "Your last keys could not be placed, because the place where you typed them had changed, so they were not made. Type them again.",
    ),
    ("status.lf", "LF"),
    ("status.mixed_endings", "Mixed"),
    (
        "status.no_level_above",
        "This is the top: there is no level above the overview.",
    ),
    ("status.ready", "Ready"),
    (
        "status.reloaded",
        "Reloaded from disk. Ctrl+Z brings back your unsaved text.",
    ),
    ("status.saved", "Saved"),
    (
        "status.saved_unconfirmed",
        "Saved, but the disk did not confirm it. If this keeps happening, check the disk.",
    ),
    (
        "status.structure_change.appeared.one",
        "That change altered this document's structure \u{2014} 1 new section was added.",
    ),
    (
        "status.structure_change.appeared.other",
        "That change altered this document's structure \u{2014} {count} new sections were added.",
    ),
    (
        "status.structure_change.both",
        "That change altered this document's structure.",
    ),
    (
        "status.structure_change.cause",
        "An unclosed <!--, <?, <script>, <!DOCTYPE or <![CDATA[ earlier in the text can do this.",
    ),
    (
        "status.structure_change.disappeared.one",
        "That change altered this document's structure \u{2014} 1 section is no longer a heading.",
    ),
    (
        "status.structure_change.disappeared.other",
        "That change altered this document's structure \u{2014} {count} sections are no longer headings.",
    ),
    ("status.structure_change.undo", "Press Ctrl+Z to undo."),
    ("status.unsaved", "Unsaved changes"),
    (
        "structure_error.internal_invariant_failed",
        "Something went wrong. Your file was not changed.",
    ),
    (
        "structure_error.invalid_syntax",
        "This file does not look valid.",
    ),
    (
        "structure_error.too_large",
        "This file is too large to show this way.",
    ),
    (
        "structure_error.unsafe_range",
        "This change could not be made safely.",
    ),
    (
        "structure_error.unsupported_feature",
        "This part can be viewed, but safe editing is not ready yet.",
    ),
    ("toolbar.redo", "Redo"),
    ("toolbar.undo", "Undo"),
    ("view.hide_document_map", "Hide Document Map"),
    ("view.show_document_map", "Show Document Map"),
    ("view.stats", "Show Statistics"),
    (
        "welcome.hint",
        "Open or create a Markdown file to get started.",
    ),
    ("welcome.tagline", "Think in layers. Write in Markdown."),
];
