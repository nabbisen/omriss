//! The one set of commands (RFC-081 §8.1).
//!
//! Every action the application can be asked to do is one variant of [`Command`]. Keys,
//! Quick Actions and the toolbar all reach the one dispatcher with it; there are no
//! string ids on that path. What a command is called, and whether Quick Actions lists
//! it, is written once, in the list below. The keys are in [`super::bindings`].
//!
//! The registry carries no runtime state: whether a command can run now is the
//! dispatcher's business.

/// What the registry knows about one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandSpec {
    /// The command.
    pub command: Command,
    /// A stable dot-namespaced name (never localized), for filtering and for keys in
    /// markup. It is never what is dispatched.
    pub id: &'static str,
    /// i18n key whose value is the human-readable command title. Empty for a command
    /// that is never shown by name (the ones that are only a key).
    pub title_key: &'static str,
    /// Whether Quick Actions lists it. A command with a key and no row there (Enter on a
    /// card) is still a command.
    pub listed: bool,
}

macro_rules! commands {
    ($($(#[$doc:meta])* $variant:ident => ($id:literal, $title:literal, $listed:literal);)*) => {
        /// One thing the application can be asked to do.
        ///
        /// The list is in display order: Quick Actions shows the listed ones in it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Command {
            $($(#[$doc])* $variant,)*
        }

        impl Command {
            /// Every command, in display order.
            pub const ALL: &'static [Command] = &[$(Command::$variant,)*];

            /// What the registry says about this command. A `match` with an arm for
            /// each variant and no other: a new one does not compile without its row.
            pub const fn spec(self) -> CommandSpec {
                match self {
                    $(Command::$variant => CommandSpec {
                        command: Command::$variant,
                        id: $id,
                        title_key: $title,
                        listed: $listed,
                    },)*
                }
            }
        }
    };
}

commands! {
    /// Open a Markdown or JSON file.
    Open => ("file.open", "menu.file.open", true);
    /// Choose a file from the recent list (RFC-083 §15 item 6). It has no key.
    OpenRecent => ("file.open_recent", "menu.file.open_recent", true);
    /// Start a new, empty document.
    New => ("file.new", "menu.file.new", true);
    /// Commit what is being typed and save.
    Save => ("file.save", "menu.file.save", true);
    /// Save to a path the user chooses.
    SaveAs => ("file.save_as", "menu.file.save_as", true);
    /// Undo the most recent edit.
    Undo => ("edit.undo", "toolbar.undo", true);
    /// Redo the most recently undone edit.
    Redo => ("edit.redo", "toolbar.redo", true);
    /// Back through the places the user has focused.
    Back => ("nav.back", "nav.back", true);
    /// Forward through the places the user has focused.
    Forward => ("nav.forward", "nav.forward", true);
    /// Zoom out one level, from a section to its parent or to the overview. Its key is
    /// Esc, where Esc does that: a search that is open, or the plain file text, is
    /// closed first (RFC-081 §8.3).
    UpOneLevel => ("nav.parent", "nav.parent", true);
    /// Show or leave the plain file text.
    ToggleRaw => ("view.raw", "raw.title", true);
    /// Show or hide the Markdown preview.
    TogglePreview => ("view.preview", "editor.preview", true);
    /// Hide or show the Document Map. Its title depends on the state:
    /// [`document_map_title_key`]; the one here is the shown state's.
    ToggleDocumentMap => ("view.document_map", "view.hide_document_map", true);
    /// Open the search panel and focus its field. It never closes it: Esc does (RFC-081 §9.2).
    Search => ("search.open", "search.title", true);
    /// Show the document's word and section counts in the status bar.
    DocumentStatistics => ("view.stats", "view.stats", true);
    /// Open the Settings dialog (RFC-083 §15). It has no key until RFC-081 §12's set is built.
    Settings => ("app.settings", "menu.settings", true);
    /// Open or close Quick Actions. Not listed in Quick Actions: choosing it there can
    /// do nothing useful (RFC-081 §8.4). Its key stays.
    QuickActions => ("palette.open", "palette.title", false);
    /// Close the search panel (Esc, while it is open). Not listed: Search only opens it.
    CloseSearch => ("search.close", "", false);
    /// Open the selected card of the overview (Enter, on a card or on no control).
    OpenCard => ("overview.open", "", false);
    /// Select the card before (Up).
    PreviousCard => ("overview.previous", "", false);
    /// Select the card after (Down).
    NextCard => ("overview.next", "", false);
}

/// The id of the Document Map toggle in the registry (RFC-087).
pub const TOGGLE_DOCUMENT_MAP: Command = Command::ToggleDocumentMap;

/// The catalog key for what the Document Map toggle will *do*, given whether the map
/// is shown now (RFC-087 §2.2). The toolbar button and Quick Actions both ask here,
/// so they always say the same words.
pub fn document_map_title_key(visible: bool) -> &'static str {
    if visible {
        "view.hide_document_map"
    } else {
        "view.show_document_map"
    }
}

/// The commands Quick Actions lists, in display order.
pub fn listed_commands() -> Vec<CommandSpec> {
    Command::ALL
        .iter()
        .map(|c| c.spec())
        .filter(|spec| spec.listed)
        .collect()
}

/// The specs in `commands` whose title (looked up through `t_fn`) or id contains
/// `query` (case-insensitive). Used by the Quick Actions filter.
pub fn filter_commands(
    commands: &[CommandSpec],
    query: &str,
    t_fn: &impl Fn(&'static str) -> String,
) -> Vec<CommandSpec> {
    if query.trim().is_empty() {
        return commands.to_vec();
    }
    let q = query.to_lowercase();
    commands
        .iter()
        .filter(|spec| {
            let title = t_fn(spec.title_key).to_lowercase();
            let id = spec.id.to_lowercase();
            title.contains(&q) || id.contains(&q)
        })
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_t(key: &'static str) -> String {
        key.to_string()
    }

    #[test]
    fn filter_returns_all_on_empty() {
        let all = listed_commands();
        assert_eq!(filter_commands(&all, "", &mock_t).len(), all.len());
    }

    #[test]
    fn filter_by_id_prefix() {
        let file_cmds = filter_commands(&listed_commands(), "file", &mock_t);
        assert!(!file_cmds.is_empty());
        assert!(file_cmds.iter().all(|c| c.id.starts_with("file.")));
    }

    /// A listed command has words, in both languages: never its own key on the screen.
    #[test]
    fn a_listed_command_has_words_in_both_languages() {
        use crate::i18n::{Locale, t};
        for cmd in Command::ALL {
            let spec = cmd.spec();
            assert_eq!(spec.command, *cmd);
            assert!(!spec.id.is_empty());
            if spec.listed {
                for locale in [Locale::En, Locale::Ja] {
                    assert_ne!(t(locale, spec.title_key), spec.title_key, "{}", spec.id);
                }
            }
        }
        for key in ["view.hide_document_map", "view.show_document_map"] {
            assert_eq!(document_map_title_key(key == "view.hide_document_map"), key);
        }
    }

    #[test]
    fn no_two_commands_share_an_id() {
        let mut ids: Vec<_> = Command::ALL.iter().map(|c| c.spec().id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    /// RFC-081 §8.4: Quick Actions does not list itself.
    #[test]
    fn quick_actions_does_not_list_itself() {
        assert!(
            listed_commands()
                .iter()
                .all(|spec| spec.command != Command::QuickActions)
        );
    }
}
