//! The icons beside the words of the buttons (RFC-080 §5.4a): **one table**, here.
//!
//! The pictures are Microsoft's Fluent UI System Icons, *Regular*, vendored as SVG in `crates/ui/assets/icons/`
//! (MIT; `THIRD-PARTY-LICENSES.md` carries the licence, and `scripts/third-party-notices.sh` holds the folder to it).
//! What a button shows is asked here and nowhere else, so the toolbar, the Document Map, the row menu and Quick
//! Actions cannot disagree, and the test below forbids one picture on two things.
//!
//! The rules the table keeps (§5.4a):
//! - an icon only where a familiar picture exists, from the list the RFC names; everything else is **none, with the
//!   reason written beside it**, rather than an invented picture;
//! - one meaning per icon and one icon per meaning: a picture is on one place only, and no two spots that sit side
//!   by side have pictures of near meaning;
//! - an icon is always beside its word, before it, and never alone (the component draws it that way).

use super::commands::Command;

/// One picture of the vendored set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    /// A plus: add a section.
    Add,
    /// An arrow down: move a section down.
    ArrowDown,
    /// A curved arrow forward: redo.
    ArrowRedo,
    /// A curved arrow back: undo.
    ArrowUndo,
    /// An arrow up: move a section up.
    ArrowUp,
    /// A bin: delete.
    Delete,
    /// A page with lines: the plain file text.
    DocumentText,
    /// A pencil: rename.
    Edit,
    /// An eye: the preview.
    Eye,
    /// A folder with an arrow up: up one level.
    FolderArrowUp,
    /// An open folder: open a file.
    FolderOpen,
    /// A panel with an arrow in: hide the Document Map.
    PanelLeftContract,
    /// A panel with an arrow out: show the Document Map.
    PanelLeftExpand,
    /// A disk: save.
    Save,
    /// A magnifier: search.
    Search,
    /// A gear: Settings.
    Settings,
    /// Lines with an arrow out: move a section out one level.
    TextIndentDecrease,
    /// Lines with an arrow in: move a section inside the one before.
    TextIndentIncrease,
}

/// The vendored file, as it is.
macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("../../assets/icons/", $name, ".svg"))
    };
}

impl Icon {
    /// Every icon of the set, in the order the notices name them.
    pub const ALL: &'static [Icon] = &[
        Icon::Add,
        Icon::ArrowDown,
        Icon::ArrowRedo,
        Icon::ArrowUndo,
        Icon::ArrowUp,
        Icon::Delete,
        Icon::DocumentText,
        Icon::Edit,
        Icon::Eye,
        Icon::FolderArrowUp,
        Icon::FolderOpen,
        Icon::PanelLeftContract,
        Icon::PanelLeftExpand,
        Icon::Save,
        Icon::Search,
        Icon::Settings,
        Icon::TextIndentDecrease,
        Icon::TextIndentIncrease,
    ];

    /// The name of its file in `crates/ui/assets/icons/`, without `.svg`.
    pub const fn file_stem(self) -> &'static str {
        match self {
            Icon::Add => "add",
            Icon::ArrowDown => "arrow_down",
            Icon::ArrowRedo => "arrow_redo",
            Icon::ArrowUndo => "arrow_undo",
            Icon::ArrowUp => "arrow_up",
            Icon::Delete => "delete",
            Icon::DocumentText => "document_text",
            Icon::Edit => "edit",
            Icon::Eye => "eye",
            Icon::FolderArrowUp => "folder_arrow_up",
            Icon::FolderOpen => "folder_open",
            Icon::PanelLeftContract => "panel_left_contract",
            Icon::PanelLeftExpand => "panel_left_expand",
            Icon::Save => "save",
            Icon::Search => "search",
            Icon::Settings => "settings",
            Icon::TextIndentDecrease => "text_indent_decrease",
            Icon::TextIndentIncrease => "text_indent_increase",
        }
    }

    /// The whole vendored file.
    pub const fn svg(self) -> &'static str {
        match self {
            Icon::Add => file!("add"),
            Icon::ArrowDown => file!("arrow_down"),
            Icon::ArrowRedo => file!("arrow_redo"),
            Icon::ArrowUndo => file!("arrow_undo"),
            Icon::ArrowUp => file!("arrow_up"),
            Icon::Delete => file!("delete"),
            Icon::DocumentText => file!("document_text"),
            Icon::Edit => file!("edit"),
            Icon::Eye => file!("eye"),
            Icon::FolderArrowUp => file!("folder_arrow_up"),
            Icon::FolderOpen => file!("folder_open"),
            Icon::PanelLeftContract => file!("panel_left_contract"),
            Icon::PanelLeftExpand => file!("panel_left_expand"),
            Icon::Save => file!("save"),
            Icon::Search => file!("search"),
            Icon::Settings => file!("settings"),
            Icon::TextIndentDecrease => file!("text_indent_decrease"),
            Icon::TextIndentIncrease => file!("text_indent_increase"),
        }
    }

    /// The outline: the `d` of the file's one `<path>`. The page draws it in its own element, in `currentColor`, so
    /// the file's fixed fill never reaches the page.
    pub fn path_data(self) -> &'static str {
        let svg = self.svg();
        let start = svg.find(" d=\"").expect("an icon has a path") + 4;
        let end = start + svg[start..].find('"').expect("the path is closed");
        &svg[start..end]
    }
}

/// The `viewBox` of every icon of the set (the 20 px Regular files).
pub const VIEW_BOX: &str = "0 0 20 20";

/// A spot a button can be, beside its word. Every [`Command`] is one; so are the actions that are not commands (the
/// Document Map's row menu, its creating buttons, the preview's way back).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spot {
    /// A command: its toolbar button or its row in Quick Actions.
    Command(Command),
    /// Show the Document Map, from its strip (the command is [`Command::ToggleDocumentMap`] while the map is shown).
    ShowMap,
    /// Leave the plain file text: the same button as "Show plain file text", the other way.
    LeavePlainText,
    /// The preview's way back to the source.
    BackToSource,
    /// The row menu's Move up.
    MoveUp,
    /// The row menu's Move down.
    MoveDown,
    /// The row menu's Move inside the previous section.
    MoveInsidePrevious,
    /// The row menu's Move out one level.
    MoveOutOneLevel,
    /// The row menu's Rename.
    Rename,
    /// The row menu's Join with the previous section.
    JoinWithPrevious,
    /// The row menu's Delete.
    Delete,
    /// "Add top-level section".
    AddTopLevel,
    /// "Inside": add a section inside the selected one.
    AddInside,
    /// "After": add a section after the selected one.
    AddAfter,
}

/// What a place shows: a picture, or none and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// This icon, before the word.
    Icon(Icon),
    /// No icon, for this reason (written for the table and the report, never shown).
    None(&'static str),
}

/// §5.4a.2: no familiar picture among the ones the RFC names.
const NOT_IN_THE_LIST: &str = "no familiar picture in the list of RFC-080 §5.4a.2; none is invented (an icon the user must learn is not a guide)";
/// Only a key, no button.
const ONLY_A_KEY: &str = "not a button: it is only a key, so there is nothing to draw an icon on";
/// A near meaning beside it.
const NEAR_MEANING: &str = "its neighbor has the picture; a second picture of near meaning is the confusion §5.4a.3 warns of";

/// The spots that **share** a picture on purpose, with the reason. §5.4a.3 is one meaning per icon: these are one
/// meaning, "add a section", and what tells them apart is their word ("Top", "Inside", "After") beside the same plus,
/// in one row of three buttons. Any other picture on two spots fails the table's test.
pub const SHARED: &[(Icon, &[Spot], &str)] = &[(
    Icon::Add,
    &[Spot::AddTopLevel, Spot::AddInside, Spot::AddAfter],
    "one meaning, add a section; the word beside it says where (Top, Inside, After), in one row of buttons",
)];

/// The one table: what each spot shows.
pub fn picture(place: Spot) -> Picture {
    use Picture::{Icon as I, None as No};
    match place {
        Spot::Command(command) => match command {
            Command::Open => I(Icon::FolderOpen),
            Command::OpenRecent => No(NEAR_MEANING),
            Command::New => No(NOT_IN_THE_LIST),
            Command::Save => I(Icon::Save),
            Command::SaveAs => No(NEAR_MEANING),
            Command::Undo => I(Icon::ArrowUndo),
            Command::Redo => I(Icon::ArrowRedo),
            Command::Back | Command::Forward => No(
                "an arrow left or right would stand beside undo and redo's arrows: four arrows of near meaning",
            ),
            Command::UpOneLevel => I(Icon::FolderArrowUp),
            Command::ToggleRaw => I(Icon::DocumentText),
            Command::TogglePreview => I(Icon::Eye),
            Command::ToggleDocumentMap => I(Icon::PanelLeftContract),
            Command::Search => I(Icon::Search),
            Command::DocumentStatistics => No(NOT_IN_THE_LIST),
            Command::Settings => I(Icon::Settings),
            Command::KeyboardShortcuts | Command::Help => No(NOT_IN_THE_LIST),
            Command::NextArea | Command::PreviousArea => No(NOT_IN_THE_LIST),
            Command::GoToToolbar | Command::GoToMap | Command::GoToWriting => No(NOT_IN_THE_LIST),
            Command::LargerText | Command::SmallerText | Command::NormalText => No(NOT_IN_THE_LIST),
            Command::QuickActions => No(
                "the menu sign it had is taken out: it reads as 'menu', and this is a list to type in; no picture in the list",
            ),
            Command::CloseSearch
            | Command::OpenCard
            | Command::PreviousCard
            | Command::NextCard => No(ONLY_A_KEY),
        },
        Spot::ShowMap => I(Icon::PanelLeftExpand),
        Spot::LeavePlainText => No(
            "the same button as Show plain file text; its word is Back, and the page picture would say 'plain text' again",
        ),
        Spot::BackToSource => No(
            "its word says it; no familiar picture, and the arrow glyph it had depends on the fonts",
        ),
        Spot::MoveUp => I(Icon::ArrowUp),
        Spot::MoveDown => I(Icon::ArrowDown),
        Spot::MoveInsidePrevious => I(Icon::TextIndentIncrease),
        Spot::MoveOutOneLevel => I(Icon::TextIndentDecrease),
        Spot::Rename => I(Icon::Edit),
        Spot::JoinWithPrevious => No(NOT_IN_THE_LIST),
        Spot::Delete => I(Icon::Delete),
        Spot::AddTopLevel => I(Icon::Add),
        Spot::AddInside | Spot::AddAfter => I(Icon::Add),
    }
}

/// The icon a place shows, if any.
pub fn icon_of(place: Spot) -> Option<Icon> {
    match picture(place) {
        Picture::Icon(icon) => Some(icon),
        Picture::None(_) => None,
    }
}

/// The icon of a command's button or Quick Actions row. The Document Map's toggle is the one command whose picture
/// follows its state: the strip that shows a hidden map is [`Spot::ShowMap`].
pub fn command_icon(command: Command, map_visible: bool) -> Option<Icon> {
    if command == Command::ToggleDocumentMap && !map_visible {
        return icon_of(Spot::ShowMap);
    }
    icon_of(Spot::Command(command))
}

/// Every place there is: every command, then the ones that are not commands.
pub fn spots() -> Vec<Spot> {
    Command::ALL
        .iter()
        .map(|&c| Spot::Command(c))
        .chain([
            Spot::ShowMap,
            Spot::LeavePlainText,
            Spot::BackToSource,
            Spot::MoveUp,
            Spot::MoveDown,
            Spot::MoveInsidePrevious,
            Spot::MoveOutOneLevel,
            Spot::Rename,
            Spot::JoinWithPrevious,
            Spot::Delete,
            Spot::AddTopLevel,
            Spot::AddInside,
            Spot::AddAfter,
        ])
        .collect()
}

#[cfg(test)]
mod tests;
