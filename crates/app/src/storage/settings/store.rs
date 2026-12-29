//! One writer (RFC-083 §10.5, §11.1).
//!
//! The settings are loaded at start into a [`SettingsStore`] the shell holds, and every change goes
//! through [`SettingsStore::update`]. **Every write first reads the file again** (the start-up reader),
//! applies the change to what it read, and **edits that file's text** with `toml_edit` (§11.3): the value
//! that changed is the only text that changes, so another omriss process's changes, a newer omriss's
//! values, a hand-edited file's comments and key order all survive. The in-memory copy becomes what was
//! written. One copy per process, written whole, is what lost one process's recent files to the other.

use std::io;
use std::path::PathBuf;

use toml_edit::{Document, Item, Value};

use super::{
    AppSettings, Loaded, Outcome, SettingValue, UnreadableWhy, WindowSize, load_settings_file,
};

/// Why settings could not be saved, in the words the notice has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveWhy {
    /// The folder or the file does not allow it (permissions, a read-only disk).
    NotAllowed,
    StorageFull,
    /// There is no settings folder on this computer.
    NoFolder,
    Other,
}

impl SaveWhy {
    pub(crate) fn of(kind: io::ErrorKind) -> Self {
        match kind {
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => {
                SaveWhy::NotAllowed
            }
            io::ErrorKind::StorageFull => SaveWhy::StorageFull,
            _ => SaveWhy::Other,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            SaveWhy::NotAllowed => "settings.why.not_allowed",
            SaveWhy::StorageFull => "settings.why.storage_full",
            SaveWhy::NoFolder => "settings.why.no_folder",
            SaveWhy::Other => "settings.why.other",
        }
    }
}

/// What the user is told about their settings (RFC-083 §10.6). Held structured, so that it is put
/// into words in the language that is current when it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SettingsNotice {
    /// The file was TOML and some values were wrong: they were not used. It loses each name as this
    /// build writes that setting, and goes when none is left (§12.4).
    Repaired { reset: Vec<SettingValue> },
    /// The file could not be used. `kept_as` is where the old one went; `None` means it is where it
    /// was, and what the user changes waits to be saved (§12.2). `at_start`: told at start-up, when the
    /// session is also running on the starting settings; at a write it is not.
    Unreadable {
        why: UnreadableWhy,
        file: PathBuf,
        kept_as: Option<PathBuf>,
        at_start: bool,
    },
    /// A change could not be written.
    CannotSave { why: SaveWhy },
    /// This session started on the starting settings, because the file could not be used, and has now
    /// read it and written into it. The screen stays as it is; what else the file holds is used at the
    /// next start (§13.2).
    ReadAgain,
}

impl SettingsNotice {
    /// What makes this notice the same notice: its kind and its cause (§12.4). A second notice with
    /// another cause is another notice, and is never dropped for the first; dismissing is by this key,
    /// never by the row it is shown in (§11.4).
    pub(crate) fn key(&self) -> String {
        match self {
            // There is one, from start-up; it keeps its key as it loses names.
            SettingsNotice::Repaired { .. } => "repaired".to_string(),
            SettingsNotice::Unreadable {
                why, file, kept_as, ..
            } => {
                let cause = match (why, kept_as) {
                    (UnreadableWhy::CannotRead(_), _) => "cannot_read",
                    (UnreadableWhy::NotToml, Some(_)) => "not_toml_set_aside",
                    (UnreadableWhy::NotToml, None) => "not_toml_left",
                };
                // The backup's name too: a second file set aside is a second notice (§13.4).
                let kept = kept_as
                    .as_ref()
                    .map(|backup| format!(":{}", backup.display()))
                    .unwrap_or_default();
                format!("unreadable:{cause}:{}{kept}", file.display())
            }
            SettingsNotice::CannotSave { why } => format!("cannot_save:{}", why.key()),
            SettingsNotice::ReadAgain => "read_again".to_string(),
        }
    }

    /// Whether this notice says that a file was left where it is. It stops being true when a later
    /// read finds nothing to leave, whether or not the write after it works (§13.3).
    pub(crate) fn says_a_file_was_left(&self) -> bool {
        matches!(self, SettingsNotice::Unreadable { kept_as: None, .. })
    }
}

/// One change to one setting, **as the change** (RFC-083 §12.1): what is kept when it could not be
/// written, and applied, in order, to the file as it is when the next write can be. A value copied
/// instead (the whole recent list) would write over what another process saved meanwhile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SettingChange {
    /// A file was opened: it goes to the front of the recent files list, unless remembering is off.
    Opened(String),
    /// The text size chosen in Settings (RFC-080 §11.1.2).
    TextSize(omriss_ui::TextSize),
    /// The colors chosen in Settings (RFC-080 §11.1.4); `Computer` is no choice, and removes the key.
    Colors(omriss_ui::Colors),
    /// The font for writing.
    WritingFont(omriss_ui::WritingFont),
    /// The line spacing.
    LineSpacing(omriss_ui::LineSpacing),
    LineWrap(bool),
    DocumentMap(bool),
    Language(String),
    /// "Same as my computer": no language is chosen, and the one detected at start is used (§10.7).
    FollowComputer,
    /// Remember recently opened files, or not (RFC-083 §15 item 2). **Turning it off clears the list in the
    /// same write** (§16 item 1): there is no moment between two writes with a list in a file that says off.
    RememberRecent(bool),
    /// Forget the recent files: the list is empty.
    ClearRecent,
    /// Put these entries back (Undo of a clear, from the dialog the clear was made in), **as a change, not a
    /// value** (§16 item 1): they are added after any file opened since, newest first, with no repeats, and
    /// when the file says remembering is off nothing is added. They are the user's own list, kept in this
    /// session until the dialog closes.
    RestoreRecent(Vec<String>),
    /// A disclosure of the Settings dialog is left open or closed. By its name, so that a name this
    /// build does not know, and one another omriss window opened, are kept.
    Disclosure {
        name: String,
        open: bool,
    },
    /// The window's size, when it is not maximised: where it is closed, and after a resize settles
    /// (§15 item 7).
    WindowSize(WindowSize),
    /// The window is maximised, or is not.
    WindowMaximized(bool),
}

impl SettingChange {
    /// The change for opening the file at `path`, if it can be listed: the list is TOML, whose strings
    /// are text, so a path that is not valid UTF-8 cannot be kept in it without being changed into a
    /// different path (RFC-068 §7.5). Such a file opens and saves at its own path all the same; it just
    /// is not remembered.
    pub(crate) fn opened(path: &std::path::Path) -> Option<Self> {
        path.to_str()
            .map(|text| SettingChange::Opened(text.to_string()))
    }

    /// The one setting it changes.
    pub(crate) fn touches(&self) -> SettingValue {
        match self {
            SettingChange::Opened(_) => SettingValue::RecentFiles,
            SettingChange::TextSize(_) => SettingValue::TextSize,
            SettingChange::Colors(_) => SettingValue::Colors,
            SettingChange::WritingFont(_) => SettingValue::WritingFont,
            SettingChange::LineSpacing(_) => SettingValue::LineSpacing,
            SettingChange::LineWrap(_) => SettingValue::LineWrap,
            SettingChange::DocumentMap(_) => SettingValue::DocumentMap,
            SettingChange::Language(_) | SettingChange::FollowComputer => SettingValue::Language,
            SettingChange::RememberRecent(_) => SettingValue::RememberRecent,
            SettingChange::ClearRecent | SettingChange::RestoreRecent(_) => {
                SettingValue::RecentFiles
            }
            SettingChange::Disclosure { .. } => SettingValue::Disclosures,
            SettingChange::WindowSize(_) => SettingValue::WindowSize,
            SettingChange::WindowMaximized(_) => SettingValue::WindowMaximized,
        }
    }

    /// The other setting it changes with that one, if any: turning remembering off empties the list.
    pub(crate) fn also_touches(&self) -> Option<SettingValue> {
        matches!(self, SettingChange::RememberRecent(false)).then_some(SettingValue::RecentFiles)
    }

    pub(crate) fn apply(&self, settings: &mut AppSettings) {
        let before = settings.clone();
        match self {
            // While remembering is off nothing is recorded (§15 item 2): the file is not listed.
            SettingChange::Opened(path) => {
                if settings.remember_recent {
                    settings.push_recent(path);
                }
            }
            SettingChange::TextSize(size) => settings.text_size = *size,
            SettingChange::Colors(colors) => settings.colors = *colors,
            SettingChange::WritingFont(font) => settings.writing_font = *font,
            SettingChange::LineSpacing(spacing) => settings.line_spacing = *spacing,
            SettingChange::LineWrap(wrap) => settings.line_wrap = *wrap,
            SettingChange::DocumentMap(visible) => settings.document_map_visible = *visible,
            SettingChange::Language(tag) => settings.language = Some(tag.clone()),
            SettingChange::FollowComputer => settings.language = None,
            SettingChange::RememberRecent(on) => {
                settings.remember_recent = *on;
                // Off and a list never meet, in any file this writes (§16 item 1).
                if !*on {
                    settings.recent_files.clear();
                }
            }
            SettingChange::ClearRecent => settings.recent_files.clear(),
            // The files opened since come first: they are the newer ones. What was cleared follows them,
            // and nothing is added to a file that says off.
            SettingChange::RestoreRecent(list) => {
                if settings.remember_recent {
                    let mut merged = settings.recent_files.clone();
                    for path in list {
                        if !merged.contains(path) {
                            merged.push(path.clone());
                        }
                    }
                    merged.truncate(super::MAX_RECENT);
                    settings.recent_files = merged;
                }
            }
            SettingChange::Disclosure { name, open } => {
                settings.open_disclosures.retain(|n| n != name);
                if *open {
                    settings.open_disclosures.push(name.clone());
                }
            }
            SettingChange::WindowSize(size) => settings.window_size = Some(*size),
            SettingChange::WindowMaximized(on) => settings.window_maximized = *on,
        }
        debug_assert!(
            only_differs_in(&before, settings, self.touches(), self.also_touches()),
            "{self:?} changed another setting"
        );
    }
}

/// What a change found at the settings file's place, when it read it before writing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Found {
    /// There is no settings folder: nothing was read.
    #[default]
    NotLooked,
    /// A file that cannot be used is there, and is left as it is.
    Left,
    /// Nothing to leave: the file was read, or there was none, or it was set aside just now.
    Clear,
}

/// What a change did, for the shell to show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SettingsUpdate {
    /// What the read before the write found.
    pub found: Found,
    /// Notices to show now: one not shown before (a file left or set aside at this write, a first failure
    /// to save).
    pub notices: Vec<SettingsNotice>,
    /// The file was written. "Could not be saved" is then removed, and so is each name of a
    /// "repaired" notice that this write has written itself (§12.4).
    pub saved: bool,
    /// The settings this write wrote (`saved` only): every one, when the file was written whole
    /// (§13.1).
    pub written: Vec<SettingValue>,
}

#[derive(Debug, Clone)]
pub(crate) struct SettingsStore {
    settings: AppSettings,
    /// `None` when there is no settings folder at all.
    path: Option<PathBuf>,
    /// The notices already told, by key. A notice is told once until a write has succeeded, so that a
    /// failure that keeps happening is not a new notice each time, and one that was dismissed does not
    /// come back at the next change.
    told: Vec<String>,
    /// The changes of this session that are not in the file yet (§12.1), in order. They are written,
    /// as changes, by the next write that can be. Never copied as values.
    pending: Vec<(u64, SettingChange)>,
    /// The number the next change gets: a write names the changes it carries, and clears those and no others.
    next_number: u64,
    /// A write is running off the window's thread (`begin` made it, `finish` has not seen it end).
    in_flight: bool,
    /// The file could not be used at start, and was left: the session runs on the starting settings and
    /// no write of it has succeeded yet (§13.2).
    started_without_the_file: bool,
    /// This session has set a file aside: the next one takes another name (§13.4).
    set_aside: bool,
    /// What writes the file: [`write_text`]. A field so that a test can make a write fail on every
    /// system and as root, where a read-only folder does not.
    writer: fn(&std::path::Path, &str) -> io::Result<()>,
}

/// What `begin` made of a change.
pub(crate) enum Begun {
    /// There is no settings folder: used, and not kept anywhere.
    Nowhere,
    /// A write is running: this change is written by the next one.
    Queued,
    /// Nothing is being written: this is the write for what waits.
    Write(WriteJob),
}

/// One write of the settings file, everything it needs taken from the store on the window's thread: it reads the file
/// again, edits it and writes it, **anywhere** (RFC-093 §4.6). It holds no store.
pub(crate) struct WriteJob {
    path: PathBuf,
    set_aside: bool,
    /// What it carries to the file, in order, each with its number.
    changes: Vec<(u64, SettingChange)>,
    /// What the file is, if there is none to edit.
    whole: AppSettings,
    writer: fn(&std::path::Path, &str) -> io::Result<()>,
}

/// What a write did, for [`SettingsStore::finish`].
pub(crate) struct WriteRan {
    /// The numbers of the changes it carried.
    carried: Vec<u64>,
    /// The file could not be used: why, and where it was moved to (`None`: it was left as it is, and not written).
    unreadable: Option<(UnreadableWhy, Option<PathBuf>)>,
    /// The file was read and is TOML.
    read_the_file: bool,
    /// The settings the file holds now and the settings it wrote, or why it could not; `None`: not written.
    result: Option<io::Result<(AppSettings, Vec<SettingValue>)>>,
}

impl WriteRan {
    /// A write that stopped before it could say what it did (its thread panicked): a write that failed.
    pub(crate) fn stopped(carried: Vec<u64>) -> Self {
        Self {
            carried,
            unreadable: None,
            read_the_file: false,
            result: Some(Err(io::Error::other("the settings writer stopped"))),
        }
    }
}

impl WriteJob {
    /// The numbers of the changes this write carries.
    pub(crate) fn carried(&self) -> Vec<u64> {
        self.changes.iter().map(|(n, _)| *n).collect()
    }

    /// Reads the file, applies what it carries, and writes it (§11.1, §11.3, §12): the work of a settings write that
    /// takes as long as the disk takes.
    pub(crate) fn run(self) -> WriteRan {
        let carried = self.carried();
        let Loaded {
            settings: mut current,
            outcome,
            text,
        } = load_settings_file(&self.path, self.set_aside);
        let mut ran = WriteRan {
            carried,
            unreadable: None,
            read_the_file: text.is_some(),
            result: None,
        };
        if let Outcome::Unreadable { why, kept_as } = outcome {
            let left = kept_as.is_none();
            ran.unreadable = Some((why, kept_as));
            if left {
                return ran;
            }
        }
        let mut keys: Vec<SettingValue> = Vec::new();
        for (_, one) in &self.changes {
            for key in std::iter::once(one.touches()).chain(one.also_touches()) {
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        ran.result = Some(match text {
            Some(text) => {
                for (_, one) in &self.changes {
                    one.apply(&mut current);
                }
                // Every write that leaves remembering off leaves no list (§16 item 1): a list a file still
                // holds with it off is gone in this very write, whatever the write is for.
                if !current.remember_recent && !current.recent_files.is_empty() {
                    current.recent_files.clear();
                    if !keys.contains(&SettingValue::RecentFiles) {
                        keys.push(SettingValue::RecentFiles);
                    }
                }
                edited_text(&text, &current, &keys)
                    .and_then(|out| (self.writer)(&self.path, &out))
                    .map(|()| (current, keys))
            }
            // Missing, or set aside just now: the session's settings are the user's settings, and
            // every one of them is what the new file holds.
            None => (self.writer)(&self.path, &new_file_text(&self.whole))
                .map(|()| (self.whole, EVERY.to_vec())),
        });
        ran
    }
}

/// A store that holds the defaults and writes nowhere: what the app has when it is started with no
/// start-up load (a test).
impl Default for SettingsStore {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            path: None,
            told: Vec::new(),
            pending: Vec::new(),
            next_number: 0,
            in_flight: false,
            started_without_the_file: false,
            set_aside: false,
            writer: write_text,
        }
    }
}

impl SettingsStore {
    /// Loads the settings: **the load at start-up.** Returns the store and what the user is to be
    /// told.
    pub(crate) fn load() -> (Self, Vec<SettingsNotice>) {
        Self::load_at(AppSettings::settings_path())
    }

    pub(crate) fn load_at(path: Option<PathBuf>) -> (Self, Vec<SettingsNotice>) {
        let Some(file) = path.clone() else {
            // No folder for settings on this computer: they work, and are not kept.
            let notice = SettingsNotice::CannotSave {
                why: SaveWhy::NoFolder,
            };
            let store = Self {
                told: vec![notice.key()],
                ..Self::default()
            };
            return (store, vec![notice]);
        };
        let Loaded {
            settings, outcome, ..
        } = load_settings_file(&file, false);
        let started_without_the_file = matches!(outcome, Outcome::Unreadable { kept_as: None, .. });
        let set_aside = matches!(
            outcome,
            Outcome::Unreadable {
                kept_as: Some(_),
                ..
            }
        );
        let mut notices = Vec::new();
        match outcome {
            Outcome::Read => {}
            Outcome::Repaired { reset } => notices.push(SettingsNotice::Repaired { reset }),
            Outcome::Unreadable { why, kept_as } => notices.push(SettingsNotice::Unreadable {
                why,
                file,
                kept_as,
                at_start: true,
            }),
        }
        (
            Self {
                settings,
                path,
                told: notices.iter().map(SettingsNotice::key).collect(),
                pending: Vec::new(),
                next_number: 0,
                in_flight: false,
                started_without_the_file,
                set_aside,
                writer: write_text,
            },
            notices,
        )
    }

    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Makes `change`, and writes it, **here**: [`begin`](Self::begin), the write, and [`finish`](Self::finish) one after
    /// the other. What the tests and the close of a window use; the running application writes off the window's thread
    /// (`shell::settings_writer`) with the same three steps.
    ///
    /// The change is used at once, whatever happens to the file. The file is then read again, as at
    /// start (§11.1):
    /// * **TOML**: the change, with every earlier one that could not be written, is applied in order to
    ///   what was read, and the file's text is edited in those values only (§11.3, §12.1);
    /// * **missing, or not TOML and set aside now**: there is nothing to merge with, so the file is
    ///   written whole from this session's settings (§12.3), and reports every setting as written
    ///   (§13.1);
    /// * **cannot be read, or cannot be set aside**: it is not written *this time*; the change stays
    ///   pending and the next change tries again (§12.2). A brief lock by another program does not
    ///   stop saving until restart.
    ///
    /// A file is written only by a write that has just read it.
    pub(crate) fn update(&mut self, change: SettingChange) -> SettingsUpdate {
        // Whatever write was running is over (a close waited for it): this one carries what it carried.
        self.in_flight = false;
        let Begun::Write(job) = self.begin(change) else {
            return SettingsUpdate::default();
        };
        let ran = job.run();
        self.finish(ran).0
    }

    /// The first step of a change: it is used at once and kept until a write has written it. `Write(job)`: nothing
    /// is being written, and this is the write for it; the caller runs it anywhere and gives what it did to
    /// [`finish`](Self::finish). `Queued`: a write is running, and this change is written by the next one, which
    /// `finish` hands back (§4.6: requests are written in order, and the latest value of a setting wins).
    /// `Nowhere`: there is no settings folder, and nothing is written.
    pub(crate) fn begin(&mut self, change: SettingChange) -> Begun {
        change.apply(&mut self.settings);
        self.remember(change);
        let Some(_) = self.path else {
            return Begun::Nowhere;
        };
        if self.in_flight {
            return Begun::Queued;
        }
        Begun::Write(self.job())
    }

    /// The write for what waits: the file, what to carry to it, and what the file is if there is none to edit.
    fn job(&mut self) -> WriteJob {
        self.in_flight = true;
        let mut whole = self.settings.clone();
        if !whole.remember_recent {
            whole.recent_files.clear();
        }
        WriteJob {
            path: self.path.clone().unwrap_or_default(),
            set_aside: self.set_aside,
            changes: self.pending.clone(),
            whole,
            writer: self.writer,
        }
    }

    /// The last step: what a write did, in the store and in what the user is told. Returns the notices, and **the
    /// next write** when changes were made while this one ran (they are written by it, in order, with anything
    /// this one could not write).
    pub(crate) fn finish(&mut self, ran: WriteRan) -> (SettingsUpdate, Option<WriteJob>) {
        self.in_flight = false;
        let mut told = SettingsUpdate {
            found: Found::Clear,
            ..SettingsUpdate::default()
        };
        if let Some((why, kept_as)) = ran.unreadable {
            match &kept_as {
                Some(_) => self.set_aside = true,
                None => told.found = Found::Left,
            }
            let file = self.path.clone().unwrap_or_default();
            self.tell(
                SettingsNotice::Unreadable {
                    why,
                    file,
                    kept_as,
                    at_start: false,
                },
                &mut told,
            );
        }
        if told.found != Found::Left {
            // What was told of a file that was left is no longer so (§13.3): forgotten here too, so that
            // the next time it is left it is told again.
            self.told
                .retain(|key| !key.starts_with("unreadable:") || is_set_aside_key(key));
            match ran.result {
                Some(Ok((now, written))) => {
                    self.settings = now;
                    // What this write wrote is written; what was asked for while it ran is still to be, and is
                    // used on top of what the file said.
                    self.pending.retain(|(n, _)| !ran.carried.contains(n));
                    for (_, change) in &self.pending {
                        change.apply(&mut self.settings);
                    }
                    // A success re-arms every notice: a later failure is told again.
                    let new = std::mem::take(&mut told.notices);
                    self.told.clear();
                    for notice in new {
                        self.tell(notice, &mut told);
                    }
                    if std::mem::take(&mut self.started_without_the_file) && ran.read_the_file {
                        self.tell(SettingsNotice::ReadAgain, &mut told);
                    }
                    told.saved = true;
                    told.written = written;
                }
                Some(Err(e)) => self.tell(
                    SettingsNotice::CannotSave {
                        why: SaveWhy::of(e.kind()),
                    },
                    &mut told,
                ),
                None => {}
            }
        }
        // Asked for while it ran: written now, whatever this one did (a failure is tried again by the next change,
        // and this is one).
        let next = self
            .pending
            .iter()
            .any(|(n, _)| ran.carried.iter().all(|c| c < n))
            .then(|| self.job());
        (told, next)
    }

    /// Keeps `change` until a write has written it. A change that a later one makes no difference to
    /// is not kept twice (the last map choice is the choice), so the list stays as short as what it
    /// says: one entry per setting, and at most the recent list's length of opened files.
    fn remember(&mut self, change: SettingChange) {
        match &change {
            SettingChange::Opened(path) => {
                self.pending
                    .retain(|(_, c)| !matches!(c, SettingChange::Opened(p) if p == path));
            }
            // One disclosure's last choice is its choice; another's is another.
            SettingChange::Disclosure { name, .. } => {
                self.pending.retain(
                    |(_, c)| !matches!(c, SettingChange::Disclosure { name: n, .. } if n == name),
                );
            }
            // A clear makes what was listed before it no longer matter; the changes in order do the rest.
            SettingChange::ClearRecent => {
                self.pending.retain(|(_, c)| {
                    !matches!(
                        c,
                        SettingChange::Opened(_)
                            | SettingChange::ClearRecent
                            | SettingChange::RestoreRecent(_)
                    )
                });
            }
            // Entries put back are a change that adds to what is there, so what was opened before it, and
            // a clear before it, still matter, in order (§16 item 1).
            SettingChange::RestoreRecent(_) => {}
            // Turned off: what was waiting to be listed is not to be (nothing is recorded while it is
            // off). Turned on again, the files opened in between are not listed either.
            SettingChange::RememberRecent(on) => {
                let on = *on;
                self.pending.retain(|(_, c)| {
                    !matches!(c, SettingChange::RememberRecent(_))
                        && (on || !matches!(c, SettingChange::Opened(_)))
                });
            }
            // Language is one setting with two changes: the later one is the choice.
            SettingChange::Language(_) | SettingChange::FollowComputer => {
                self.pending.retain(|(_, c)| {
                    !matches!(
                        c,
                        SettingChange::Language(_) | SettingChange::FollowComputer
                    )
                });
            }
            other => {
                let kind = std::mem::discriminant(other);
                self.pending
                    .retain(|(_, c)| std::mem::discriminant(c) != kind);
            }
        }
        self.pending.push((self.next_number, change));
        self.next_number += 1;
        let opened = self
            .pending
            .iter()
            .filter(|(_, c)| matches!(c, SettingChange::Opened(_)))
            .count();
        if opened > super::MAX_RECENT
            && let Some(oldest) = self
                .pending
                .iter()
                .position(|(_, c)| matches!(c, SettingChange::Opened(_)))
        {
            self.pending.remove(oldest);
        }
    }

    /// Adds `notice` to what this update tells, unless it was told already.
    fn tell(&mut self, notice: SettingsNotice, told: &mut SettingsUpdate) {
        let key = notice.key();
        if !self.told.contains(&key) {
            self.told.push(key);
            told.notices.push(notice);
        }
    }
}

/// Whether `key` is that of a file set aside: that stays true, unlike a file that was left.
fn is_set_aside_key(key: &str) -> bool {
    key.starts_with("unreadable:not_toml_set_aside:")
}

/// Copies one setting from `from` to `to`.
fn copy_value(to: &mut AppSettings, from: &AppSettings, which: SettingValue) {
    match which {
        SettingValue::RecentFiles | SettingValue::SomeRecentFiles => {
            to.recent_files = from.recent_files.clone()
        }
        SettingValue::TextSize => to.text_size = from.text_size,
        SettingValue::Colors => to.colors = from.colors,
        SettingValue::WritingFont => to.writing_font = from.writing_font,
        SettingValue::LineSpacing => to.line_spacing = from.line_spacing,
        SettingValue::LineWrap => to.line_wrap = from.line_wrap,
        SettingValue::DocumentMap => to.document_map_visible = from.document_map_visible,
        SettingValue::Language => to.language = from.language.clone(),
        SettingValue::RememberRecent => to.remember_recent = from.remember_recent,
        SettingValue::Disclosures => to.open_disclosures = from.open_disclosures.clone(),
        SettingValue::WindowSize => to.window_size = from.window_size,
        SettingValue::WindowMaximized => to.window_maximized = from.window_maximized,
    }
}

/// Whether `a` and `b` agree on every setting but `which` (the store's check that a change touches the
/// one setting it says it does).
fn only_differs_in(
    a: &AppSettings,
    b: &AppSettings,
    which: SettingValue,
    and: Option<SettingValue>,
) -> bool {
    let mut b = b.clone();
    copy_value(&mut b, a, which);
    if let Some(and) = and {
        copy_value(&mut b, a, and);
    }
    &b == a
}

/// The value of `which` in `settings`, as TOML. `None`: the key is not in the file (no language chosen).
fn toml_value(settings: &AppSettings, which: SettingValue) -> Option<Value> {
    Some(match which {
        SettingValue::RecentFiles | SettingValue::SomeRecentFiles => {
            Value::Array(settings.recent_files.iter().map(String::as_str).collect())
        }
        SettingValue::TextSize => Value::from(i64::from(settings.text_size.percent())),
        SettingValue::WritingFont => Value::from(settings.writing_font.attr()),
        SettingValue::LineSpacing => Value::from(settings.line_spacing.attr()),
        // No choice: no key, as with the language.
        SettingValue::Colors => match settings.colors {
            omriss_ui::Colors::Computer => return None,
            chosen => Value::from(chosen.attr()),
        },
        SettingValue::LineWrap => Value::from(settings.line_wrap),
        SettingValue::DocumentMap => Value::from(settings.document_map_visible),
        SettingValue::Language => Value::from(settings.language.as_deref()?),
        SettingValue::RememberRecent => Value::from(settings.remember_recent),
        SettingValue::Disclosures => Value::Array(
            settings
                .open_disclosures
                .iter()
                .map(String::as_str)
                .collect(),
        ),
        // No size chosen: no key (the window opens at its default size).
        SettingValue::WindowSize => {
            let size = settings.window_size?;
            Value::Array(
                [i64::from(size.width), i64::from(size.height)]
                    .into_iter()
                    .collect(),
            )
        }
        SettingValue::WindowMaximized => Value::from(settings.window_maximized),
    })
}

/// Sets `which`'s key in `doc`: the value's text is replaced and the comment and spacing around it are
/// kept; a key that is not there is added at the end; no value removes the key.
fn put(doc: &mut Document, settings: &AppSettings, which: SettingValue) {
    let key = which.key();
    let Some(mut new) = toml_value(settings, which) else {
        doc.as_table_mut().remove(key);
        return;
    };
    match doc.as_table_mut().get_mut(key) {
        Some(item) => match item.as_value_mut() {
            Some(old) => {
                *new.decor_mut() = old.decor().clone();
                *old = new;
            }
            // A table or the like where a value belongs: replaced (it was not a value this build reads).
            None => *item = Item::Value(new),
        },
        None => {
            doc.as_table_mut().insert(key, Item::Value(new));
        }
    }
}

/// The file's text, edited in the settings in `which`: only those values' text changes.
fn edited_text(text: &str, settings: &AppSettings, which: &[SettingValue]) -> io::Result<String> {
    let mut doc: Document = text.parse().map_err(io::Error::other)?;
    for one in which {
        put(&mut doc, settings, *one);
    }
    Ok(restore_style(text, doc.to_string()))
}

/// `toml_edit` reads every line ending as `\n` and drops a byte order mark; a file that was edited on
/// Windows has `\r\n`, and may begin with one. The edited text gets them back, so that the only text
/// that differs from the file is the value that changed (§11.3). The file is written with **the first
/// line ending it has** (§12.5): one that mixes them is written in that style throughout.
fn restore_style(original: &str, mut edited: String) -> String {
    let first_is_crlf = original
        .find('\n')
        .is_some_and(|at| at > 0 && original.as_bytes()[at - 1] == b'\r');
    if first_is_crlf {
        edited = edited.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    match original.strip_prefix('\u{feff}') {
        Some(_) => format!("\u{feff}{edited}"),
        None => edited,
    }
}

/// Every setting this version has: what a new file holds.
const EVERY: [SettingValue; 12] = [
    SettingValue::RecentFiles,
    SettingValue::TextSize,
    SettingValue::Colors,
    SettingValue::WritingFont,
    SettingValue::LineSpacing,
    SettingValue::LineWrap,
    SettingValue::DocumentMap,
    SettingValue::Language,
    SettingValue::RememberRecent,
    SettingValue::Disclosures,
    SettingValue::WindowSize,
    SettingValue::WindowMaximized,
];

/// The text of a new settings file: every setting this version has.
fn new_file_text(settings: &AppSettings) -> String {
    let mut doc = Document::new();
    for one in EVERY {
        put(&mut doc, settings, one);
    }
    doc.to_string()
}

/// Writes the settings file, creating its folder, through the same durable write as a document
/// (RFC-068 §7.1): the old file is intact until the new one is complete and renamed over it.
fn write_text(path: &std::path::Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::file::durable_write::write_durably(path, text.as_bytes()).map(|_| ())
}

/// A whole new file from `settings` (a test's fixture).
#[cfg(test)]
pub(crate) fn write_settings(path: &std::path::Path, settings: &AppSettings) -> io::Result<()> {
    write_text(path, &new_file_text(settings))
}

#[cfg(test)]
impl SettingsStore {
    /// A store that holds `settings` and writes nowhere: what the layout check starts a view with.
    pub(crate) fn holding(settings: AppSettings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    /// The store of the file at `path`, whose writes are `writer`: a test that holds a write, or fails it.
    pub(crate) fn writing_with(
        path: PathBuf,
        writer: fn(&std::path::Path, &str) -> io::Result<()>,
    ) -> Self {
        let (mut store, _) = Self::load_at(Some(path));
        store.writer = writer;
        store
    }

    /// Whether a write is running (`begin` made it and `finish` has not seen it end).
    pub(crate) fn is_writing(&self) -> bool {
        self.in_flight
    }

    /// From now on every write fails (a full disk, say), whatever the system.
    pub(crate) fn fail_writes(&mut self) {
        self.writer = |_, _| Err(io::Error::new(io::ErrorKind::PermissionDenied, "a test"));
    }

    /// How many changes wait to be written.
    pub(crate) fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// From now on writes work again.
    pub(crate) fn writes_work_again(&mut self) {
        self.writer = write_text;
    }
}
