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
    /// i18n key whose value is the one-line description Quick Actions shows under the title (RFC-081 §3.3). Empty
    /// for a command that is not listed.
    pub description_key: &'static str,
    /// Whether Quick Actions lists it. A command with a key and no row there (Enter on a
    /// card) is still a command.
    pub listed: bool,
}

macro_rules! commands {
    ($($(#[$doc:meta])* $variant:ident => ($id:literal, $title:literal, $desc:literal, $listed:literal);)*) => {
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
                        description_key: $desc,
                        listed: $listed,
                    },)*
                }
            }
        }
    };
}

commands! {
    /// Open a Markdown or JSON file.
    Open => ("file.open", "menu.file.open", "palette.desc.file.open", true);
    /// Choose a file from the recent list (RFC-083 §15 item 6). It has no key.
    OpenRecent => ("file.open_recent", "menu.file.open_recent", "palette.desc.file.open_recent", true);
    /// Start a new, empty document.
    New => ("file.new", "menu.file.new", "palette.desc.file.new", true);
    /// Commit what is being typed and save.
    Save => ("file.save", "menu.file.save", "palette.desc.file.save", true);
    /// Save to a path the user chooses.
    SaveAs => ("file.save_as", "menu.file.save_as", "palette.desc.file.save_as", true);
    /// Undo the most recent edit.
    Undo => ("edit.undo", "toolbar.undo", "palette.desc.edit.undo", true);
    /// Redo the most recently undone edit.
    Redo => ("edit.redo", "toolbar.redo", "palette.desc.edit.redo", true);
    /// Back through the places the user has focused.
    Back => ("nav.back", "nav.back", "palette.desc.nav.back", true);
    /// Forward through the places the user has focused.
    Forward => ("nav.forward", "nav.forward", "palette.desc.nav.forward", true);
    /// Zoom out one level, from a section to its parent or to the overview. Its key is
    /// Esc, where Esc does that: a search that is open, or the plain file text, is
    /// closed first (RFC-081 §8.3).
    UpOneLevel => ("nav.parent", "nav.parent", "palette.desc.nav.parent", true);
    /// Show or leave the plain file text.
    ToggleRaw => ("view.raw", "raw.title", "palette.desc.view.raw", true);
    /// Show or hide the Markdown preview.
    TogglePreview => ("view.preview", "editor.preview", "palette.desc.view.preview", true);
    /// Hide or show the Document Map. Its title depends on the state:
    /// [`document_map_title_key`]; the one here is the shown state's.
    ToggleDocumentMap => ("view.document_map", "view.hide_document_map", "palette.desc.view.document_map", true);
    /// Open the search panel and focus its field. It never closes it: Esc does (RFC-081 §9.2).
    Search => ("search.open", "search.title", "palette.desc.search.open", true);
    /// Show the document's word and section counts in the status bar.
    DocumentStatistics => ("view.stats", "view.stats", "palette.desc.view.stats", true);
    /// Open the Settings dialog (RFC-083 §15). It has no key until RFC-081 §12's set is built.
    Settings => ("app.settings", "menu.settings", "palette.desc.app.settings", true);
    /// Show every keyboard shortcut, grouped by area (RFC-081 §3.3a, §11.1): a reference inside Quick Actions.
    KeyboardShortcuts => ("help.keys", "palette.keys.title", "palette.desc.help.keys", true);
    /// Help: Quick Actions, opened at "Keys here" (F1, RFC-081 §12.1).
    Help => ("help.here", "palette.help.title", "palette.desc.help.here", true);
    /// The next part of the window: the toolbar, the Document Map (if shown), the Writing Area, the preview (if
    /// open), and round (F6, RFC-081 §12.1).
    NextArea => ("nav.next_area", "nav.next_area", "palette.desc.nav.next_area", true);
    /// The part before it (Shift+F6).
    PreviousArea => ("nav.previous_area", "nav.previous_area", "palette.desc.nav.previous_area", true);
    /// Put the keyboard on the toolbar. Works from anywhere but a dialog (RFC-081 §11.1.4).
    GoToToolbar => ("nav.go_toolbar", "nav.go_toolbar", "palette.desc.nav.go_toolbar", true);
    /// Put the keyboard on the Document Map's current section. **Shows a hidden map** first, and does not hide it
    /// again (RFC-081 §11.1.4).
    GoToMap => ("nav.go_map", "nav.go_map", "palette.desc.nav.go_map", true);
    /// Put the keyboard in the Writing Area. Works from anywhere but a dialog.
    GoToWriting => ("nav.go_writing", "nav.go_writing", "palette.desc.nav.go_writing", true);
    /// One size larger, of the sizes RFC-080 offers (Ctrl++, RFC-081 §12.1).
    LargerText => ("view.text_larger", "view.text_larger", "palette.desc.view.text_larger", true);
    /// One size smaller (Ctrl+-).
    SmallerText => ("view.text_smaller", "view.text_smaller", "palette.desc.view.text_smaller", true);
    /// The normal size (Ctrl+0).
    NormalText => ("view.text_normal", "view.text_normal", "palette.desc.view.text_normal", true);
    /// Open or close Quick Actions. Not listed in Quick Actions: choosing it there can
    /// do nothing useful (RFC-081 §8.4). Its key stays.
    QuickActions => ("palette.open", "palette.title", "", false);
    /// Close the search panel (Esc, while it is open). Not listed: Search only opens it.
    CloseSearch => ("search.close", "", "", false);
    /// Open the selected card of the overview (Enter, on a card or on no control).
    OpenCard => ("overview.open", "", "", false);
    /// Select the card before (Up).
    PreviousCard => ("overview.previous", "", "", false);
    /// Select the card after (Down).
    NextCard => ("overview.next", "", "", false);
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

/// The catalog key of the group a listed command is under when Quick Actions opens with nothing typed
/// (RFC-081 §3.3: "grouped by area"). Taken from the id's first part, so a new command is grouped by the name
/// it already has, and one without a group fails the test below rather than landing nowhere.
pub fn group_key(spec: &CommandSpec) -> &'static str {
    match spec.id.split('.').next().unwrap_or("") {
        "file" => "palette.group.file",
        "edit" => "palette.group.edit",
        "nav" => "palette.group.navigation",
        "view" => "palette.group.view",
        "search" => "palette.group.search",
        _ => "palette.group.app",
    }
}

/// The commands the toolbar has a button for, **in the toolbar's order** (RFC-080 §15.1 items 1 and 2): what the buttons
/// are, left to right, before Quick Actions' own button (which is the last, and never leaves). The toolbar's markup is held
/// to this list by a test, and Quick Actions opens with these first, under "Toolbar", whichever of the buttons have left
/// for want of room.
pub const TOOLBAR_COMMANDS: [Command; 10] = [
    Command::Open,
    Command::OpenRecent,
    Command::Save,
    Command::SaveAs,
    Command::Undo,
    Command::Redo,
    Command::Back,
    Command::Forward,
    Command::Search,
    Command::Settings,
];

/// The order in which the toolbar's buttons leave it when there is not room (RFC-080 §15.1 item 1): the first is the first to
/// go. A button leaves whole, with its word; Quick Actions' own button is not in the list because it never leaves. What has
/// another way (keys, the breadcrumb's Up, Quick Actions) goes before what a newcomer needs.
pub const TOOLBAR_LEAVING_ORDER: [Command; 10] = [
    Command::Forward,
    Command::Back,
    Command::OpenRecent,
    Command::SaveAs,
    Command::Redo,
    Command::Search,
    Command::Undo,
    Command::Open,
    Command::Save,
    Command::Settings,
];

/// Where a toolbar command stands in the order of leaving, from 1 (the first to go): the number the toolbar's markup carries
/// (`data-leaves`) and the style sheet's thresholds are written against.
pub fn toolbar_leaves_at(command: Command) -> Option<usize> {
    TOOLBAR_LEAVING_ORDER
        .iter()
        .position(|c| *c == command)
        .map(|at| at + 1)
}

/// The catalog key of the group the toolbar's commands are under when Quick Actions opens with nothing typed.
pub const TOOLBAR_GROUP_KEY: &str = "palette.group.toolbar";

/// The group a listed command is under in Quick Actions' list with nothing typed: "Toolbar" for a toolbar command, the
/// area it belongs to ([`group_key`]) for every other.
pub fn palette_group_key(spec: &CommandSpec) -> &'static str {
    if TOOLBAR_COMMANDS.contains(&spec.command) {
        TOOLBAR_GROUP_KEY
    } else {
        group_key(spec)
    }
}

/// `commands` as Quick Actions lists them with nothing typed (RFC-080 §15.1 item 2): the toolbar's commands first, in the
/// toolbar's order, then every other in the order it had. Each command once: one that is on the toolbar is not also under
/// its area.
pub fn toolbar_first(commands: &[CommandSpec]) -> Vec<CommandSpec> {
    let mut first: Vec<CommandSpec> = TOOLBAR_COMMANDS
        .iter()
        .filter_map(|c| commands.iter().find(|s| s.command == *c).copied())
        .collect();
    first.extend(
        commands
            .iter()
            .filter(|s| !TOOLBAR_COMMANDS.contains(&s.command))
            .copied(),
    );
    first
}

/// The commands Quick Actions lists, in display order.
pub fn listed_commands() -> Vec<CommandSpec> {
    Command::ALL
        .iter()
        .map(|c| c.spec())
        .filter(|spec| spec.listed)
        .collect()
}

/// The specs in `commands` whose **title**, **description** (looked up through `t_fn`), **id** or **keys**
/// (`keys_of`: every key the command has, written as shown) contain `query`, ignoring case (RFC-081 §3.3: typing
/// "ctrl+s" finds Save). A space in the query matches a `+` in a key. Used by the Quick Actions filter.
pub fn filter_commands(
    commands: &[CommandSpec],
    query: &str,
    t_fn: &impl Fn(&'static str) -> String,
    keys_of: &impl Fn(Command) -> String,
) -> Vec<CommandSpec> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return commands.to_vec();
    }
    let as_key = q.split_whitespace().collect::<Vec<_>>().join("+");
    // What a command matched on decides where it stands: by its name first (what the user typed is most likely the
    // name), then by its id, then by its key, and last by a word of what it does (typing "back" finds Back before it
    // finds Undo, which "takes back" a change). Within each, the list's own order.
    let mut ranked: Vec<(u8, CommandSpec)> = commands
        .iter()
        .filter_map(|spec| {
            let title = t_fn(spec.title_key).to_lowercase();
            let description = if spec.description_key.is_empty() {
                String::new()
            } else {
                t_fn(spec.description_key).to_lowercase()
            };
            let id = spec.id.to_lowercase();
            let keys = keys_of(spec.command).to_lowercase();
            let rank = if title.contains(&q) {
                0
            } else if id.contains(&q) {
                1
            } else if keys.contains(&as_key) {
                2
            } else if description.contains(&q) {
                3
            } else {
                return None;
            };
            Some((rank, *spec))
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, spec)| spec).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_t(key: &'static str) -> String {
        key.to_string()
    }

    fn no_keys(_: Command) -> String {
        String::new()
    }

    #[test]
    fn filter_returns_all_on_empty() {
        let all = listed_commands();
        assert_eq!(
            filter_commands(&all, "", &mock_t, &no_keys).len(),
            all.len()
        );
    }

    #[test]
    fn filter_by_id_prefix() {
        let file_cmds = filter_commands(&listed_commands(), "file", &mock_t, &no_keys);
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
                    // A one-line description (RFC-081 §3.3), in both languages.
                    assert!(!spec.description_key.is_empty(), "{}", spec.id);
                    let d = t(locale, spec.description_key);
                    assert_ne!(d, spec.description_key, "{} {locale:?}", spec.id);
                    assert!(
                        !d.contains('\n') && d.chars().count() <= 90,
                        "{}: {d}",
                        spec.id
                    );
                }
            } else {
                assert!(spec.description_key.is_empty(), "{}", spec.id);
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

    /// Every listed command is under a group that has words.
    #[test]
    fn every_listed_command_is_in_a_group_with_words() {
        use crate::i18n::{Locale, t};
        for spec in listed_commands() {
            let group = group_key(&spec);
            for locale in [Locale::En, Locale::Ja] {
                assert_ne!(t(locale, group), group, "{}", spec.id);
            }
        }
        assert_eq!(group_key(&Command::Save.spec()), "palette.group.file");
        assert_eq!(group_key(&Command::Undo.spec()), "palette.group.edit");
        assert_eq!(group_key(&Command::Search.spec()), "palette.group.search");
    }

    /// The id is searchable too (what the first Quick Actions found by), so a query that is in no title, line or key
    /// and only in an id still finds the command.
    #[test]
    fn a_query_in_nothing_but_the_id_finds_the_command() {
        use crate::i18n::{Locale, t};
        let t_fn = |key: &'static str| t(Locale::En, key).to_string();
        let no_keys = |_: Command| String::new();
        let found = filter_commands(&listed_commands(), "go_map", &t_fn, &no_keys);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].command, Command::GoToMap);
    }

    /// What was typed is most likely a name: a match on the name stands before a match on what a command does, so Enter
    /// on the first row does what the user typed ("back" is Back, not Undo, whose line says it takes a change back).
    #[test]
    fn a_match_on_the_name_stands_before_a_match_on_what_it_does() {
        use crate::i18n::{Locale, t};
        use crate::interface::bindings::{Platform, all_labels};
        let t_fn = |key: &'static str| t(Locale::En, key).to_string();
        let keys = |c: Command| all_labels(c, Platform::Other).join(" ");
        let found = filter_commands(&listed_commands(), "back", &t_fn, &keys);
        assert_eq!(
            found.first().map(|s| s.command),
            Some(Command::Back),
            "{found:?}"
        );
        assert!(
            found.iter().any(|s| s.command == Command::Undo),
            "Undo is still found, by what it does"
        );
        let undo = found
            .iter()
            .position(|s| s.command == Command::Undo)
            .unwrap();
        assert!(undo > 0);
        // The order within what matched on the name is the list's own.
        let all = filter_commands(&listed_commands(), "", &t_fn, &keys);
        assert_eq!(all, listed_commands());
    }

    /// Each command says what it does in words of its own: two commands with the one line say nothing of either.
    #[test]
    fn every_listed_command_has_a_description_of_its_own_in_both_languages() {
        use crate::i18n::{Locale, t};
        for locale in [Locale::En, Locale::Ja] {
            let mut seen = std::collections::BTreeMap::new();
            for spec in listed_commands() {
                let said = t(locale, spec.description_key);
                assert_ne!(said, spec.description_key, "{}", spec.id);
                if let Some(other) = seen.insert(said, spec.id) {
                    panic!(
                        "{other} and {} are described in the same words: {said}",
                        spec.id
                    );
                }
            }
        }
    }

    /// RFC-081 §3.3: typing a key finds its command, and so does a word of its description.
    #[test]
    fn the_filter_finds_a_command_by_its_key_and_by_its_description() {
        use crate::i18n::{Locale, t};
        use crate::interface::bindings::{Platform, all_labels};
        let t_fn = |key: &'static str| t(Locale::En, key).to_string();
        let keys = |c: Command| all_labels(c, Platform::Other).join(" ");
        let found = |q: &str| -> Vec<Command> {
            filter_commands(&listed_commands(), q, &t_fn, &keys)
                .iter()
                .map(|s| s.command)
                .collect()
        };
        assert!(found("ctrl+s").contains(&Command::Save));
        assert!(found("Ctrl+Shift+S").contains(&Command::SaveAs));
        assert!(
            found("ctrl s").contains(&Command::Save),
            "a space is a plus"
        );
        assert!(
            found("take back").contains(&Command::Undo),
            "by its description"
        );
        assert!(found("recent").contains(&Command::OpenRecent));
        assert!(found("zzzzz").is_empty());
    }

    /// RFC-080 §15.1 item 2: with nothing typed, the toolbar's commands are the first group, in the toolbar's order, whatever
    /// else is listed, and each command is listed once.
    #[test]
    fn the_toolbar_commands_come_first_in_the_toolbars_order_and_each_command_once() {
        use crate::i18n::{Locale, t};
        let all = listed_commands();
        let ordered = toolbar_first(&all);
        assert_eq!(ordered.len(), all.len(), "no command is lost or doubled");
        let head: Vec<Command> = ordered
            .iter()
            .take(TOOLBAR_COMMANDS.len())
            .map(|s| s.command)
            .collect();
        assert_eq!(head, TOOLBAR_COMMANDS.to_vec());
        // Every command that is not on the toolbar keeps the order it had.
        let rest: Vec<Command> = ordered
            .iter()
            .skip(TOOLBAR_COMMANDS.len())
            .map(|s| s.command)
            .collect();
        let was: Vec<Command> = all
            .iter()
            .map(|s| s.command)
            .filter(|c| !TOOLBAR_COMMANDS.contains(c))
            .collect();
        assert_eq!(rest, was);
        for command in TOOLBAR_COMMANDS {
            assert!(
                all.iter().any(|s| s.command == command),
                "{command:?} is listed"
            );
            assert_eq!(palette_group_key(&command.spec()), TOOLBAR_GROUP_KEY);
        }
        assert_eq!(
            palette_group_key(&Command::New.spec()),
            "palette.group.file"
        );
        for locale in [Locale::En, Locale::Ja] {
            assert_ne!(t(locale, TOOLBAR_GROUP_KEY), TOOLBAR_GROUP_KEY);
        }
        // Quick Actions' own button is not one of the ten: it never leaves, and is not listed.
        assert!(!TOOLBAR_COMMANDS.contains(&Command::QuickActions));
    }

    /// RFC-080 §15.1 item 1: the order of leaving is the order the RFC gives, holds the same ten commands as the toolbar, and
    /// has Quick Actions' button nowhere.
    #[test]
    fn the_toolbar_buttons_leave_in_the_order_the_rfc_gives() {
        assert_eq!(
            TOOLBAR_LEAVING_ORDER,
            [
                Command::Forward,
                Command::Back,
                Command::OpenRecent,
                Command::SaveAs,
                Command::Redo,
                Command::Search,
                Command::Undo,
                Command::Open,
                Command::Save,
                Command::Settings,
            ]
        );
        let mut left = TOOLBAR_LEAVING_ORDER.to_vec();
        let mut there = TOOLBAR_COMMANDS.to_vec();
        left.sort_by_key(|c| c.spec().id);
        there.sort_by_key(|c| c.spec().id);
        assert_eq!(left, there, "the same ten buttons");
        assert_eq!(toolbar_leaves_at(Command::Forward), Some(1));
        assert_eq!(toolbar_leaves_at(Command::Settings), Some(10));
        assert_eq!(toolbar_leaves_at(Command::QuickActions), None);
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
