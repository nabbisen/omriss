//! GUI internationalization (RFC-043).
//!
//! Catalogs are static key→string tables compiled into the binary. Lookup
//! falls back in this order: requested locale → English → the key itself.
//! `omriss-core` stays locale-free; only GUI strings live here.

mod en;
mod ja;

/// Locales shipped with the GUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    /// English (fallback locale).
    #[default]
    En,
    /// Japanese.
    Ja,
}

impl Locale {
    /// All locales the GUI can render, in menu order.
    pub const ALL: &'static [Locale] = &[Locale::En, Locale::Ja];

    /// BCP 47 language tag.
    pub fn tag(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ja => "ja",
        }
    }

    /// Writing direction, as HTML's `dir` takes it (RFC-079 §3.1). Each locale names its own, so
    /// that a new one cannot be added without saying it.
    pub fn direction(self) -> &'static str {
        match self {
            Locale::En | Locale::Ja => "ltr",
        }
    }

    /// Native display name, used by the language switcher. It is the language's name **in that language**: wherever it is
    /// shown it is a piece of its own, [`Piece::In`] with this locale's [`tag`](Self::tag) (RFC-092 §12.2).
    pub fn native_name(self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Ja => "日本語",
        }
    }

    /// The language's own name as a piece of a sentence or a label, in its own language.
    pub fn named_in_itself(self) -> Piece {
        Piece::In(self.tag().to_string(), self.native_name().to_string())
    }

    /// Parses a language tag (or its primary subtag) into a supported locale.
    pub fn from_tag(tag: &str) -> Option<Locale> {
        // `-` and `_` separate language from region, `.` a codeset (`ja.UTF-8`, a
        // `LANG` with no region), `@` a modifier (`en@euro`): the first segment is
        // the language in every one.
        let primary = tag.split(['-', '_', '.', '@']).next().unwrap_or(tag);
        match primary.to_ascii_lowercase().as_str() {
            "en" => Some(Locale::En),
            "ja" => Some(Locale::Ja),
            _ => None,
        }
    }

    fn catalog(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Locale::En => en::CATALOG,
            Locale::Ja => ja::CATALOG,
        }
    }
}

fn lookup(catalog: &'static [(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    catalog
        .binary_search_by(|(entry, _)| entry.cmp(&key))
        .ok()
        .map(|found| catalog[found].1)
}

/// Translates `key` for `locale`.
///
/// Missing keys fall back to English; keys absent there too are returned
/// verbatim so the GUI never renders an empty label (RFC-043 §4).
pub fn t<'key>(locale: Locale, key: &'key str) -> &'key str
where
    'static: 'key,
{
    lookup(locale.catalog(), key)
        .or_else(|| lookup(Locale::En.catalog(), key))
        .unwrap_or(key)
}

/// Translates `key` for `locale` and substitutes named placeholders
/// (RFC-073 §4.1): `{count}` in the catalog value is replaced by the value
/// paired with `"count"` in `args`.
///
/// Placeholders are **named**, never positional, so a translator can move them
/// and the catalog says what each one is. `t` is unchanged and remains the
/// lookup for the static keys; only messages that carry a value use this.
///
/// Substitution is a single pass over the template, so a value that itself
/// contains `{name}` is inserted literally and never expanded again. A
/// placeholder with no matching argument is left in place — a visible
/// defect, not a silently dropped number. An argument no placeholder names
/// is ignored. A `{` with no closing `}` is literal text.
pub fn t_args(locale: Locale, key: &str, args: &[(&str, &str)]) -> String {
    let args: Vec<(&str, Arg)> = args.iter().map(|(n, v)| (*n, Arg::Words(v))).collect();
    pieces_text(&t_pieces(locale, key, &args))
}

/// What a placeholder is filled with (RFC-079 §9 item 2): words of the interface's, or the user's own text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg<'a> {
    /// A word, number or name the interface made: it is part of the sentence.
    Words(&'a str),
    /// The user's text (a file's path, a title): it is **its own element** with `lang=""`, so a screen reader
    /// does not speak it in the interface's language.
    Theirs(&'a str),
    /// A name in **its own language**, which is neither the sentence's nor unknown (RFC-092 §12.2): a language's name in
    /// that language ("日本語" inside an English sentence). It is its own element with `lang` set to the tag, so a screen
    /// reader speaks it in that voice. `(tag, name)`.
    In(&'a str, &'a str),
}

/// A part of a sentence: the interface's words, or the user's own text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Words(String),
    Theirs(String),
    /// A name in its own language: `(BCP 47 tag, name)`. See [`Arg::In`].
    In(String, String),
}

impl Piece {
    /// The text of the piece, whoever's it is.
    pub fn text(&self) -> &str {
        match self {
            Piece::Words(text) | Piece::Theirs(text) | Piece::In(_, text) => text,
        }
    }
}

/// The pieces as one string: the sentence as it reads.
pub fn pieces_text(pieces: &[Piece]) -> String {
    pieces.iter().map(Piece::text).collect()
}

/// [`t_args`], with the user's text kept apart: **one rule for a sentence that holds the user's text** (RFC-079 §9
/// item 2). The sentence is the interface's, in the interface's language; the user's part is its own piece, which
/// the page draws as an element with `lang=""`. The words around it are the pieces of the template, joined
/// where nothing separates them, so a sentence with no user text is one piece. Substitution is as in
/// [`t_args`]: a single pass, a placeholder with no argument left in place, a `{` with no `}` literal.
pub fn t_pieces(locale: Locale, key: &str, args: &[(&str, Arg)]) -> Vec<Piece> {
    let template = lookup(locale.catalog(), key)
        .or_else(|| lookup(Locale::En.catalog(), key))
        .unwrap_or(key);
    let mut out: Vec<Piece> = Vec::new();
    let mut words = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        words.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                match args.iter().find(|(arg, _)| *arg == name) {
                    Some((_, Arg::Words(value))) => words.push_str(value),
                    Some((_, Arg::Theirs(value))) => {
                        if !words.is_empty() {
                            out.push(Piece::Words(std::mem::take(&mut words)));
                        }
                        out.push(Piece::Theirs((*value).to_string()));
                    }
                    Some((_, Arg::In(tag, name))) => {
                        if !words.is_empty() {
                            out.push(Piece::Words(std::mem::take(&mut words)));
                        }
                        out.push(Piece::In((*tag).to_string(), (*name).to_string()));
                    }
                    None => {
                        words.push('{');
                        words.push_str(name);
                        words.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                words.push('{');
                rest = after;
            }
        }
    }
    words.push_str(rest);
    if !words.is_empty() {
        out.push(Piece::Words(words));
    }
    out
}

/// The names of the `{placeholder}`s in a catalog value, in order of first
/// appearance and without repeats. Same grammar as [`t_args`].
#[cfg(test)]
pub(crate) fn placeholders(template: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        let name = &after[..close];
        if !found.contains(&name) {
            found.push(name);
        }
        rest = &after[close + 1..];
    }
    found
}

#[cfg(test)]
pub(crate) fn catalogs() -> &'static [(Locale, &'static [(&'static str, &'static str)])] {
    static ALL: [(Locale, &[(&str, &str)]); 2] =
        [(Locale::En, en::CATALOG), (Locale::Ja, ja::CATALOG)];
    &ALL
}
