//! RFC-080 §5.1, §5.5, §11.2 (PR 4): the font the user writes in, and the space between lines.
//!
//! Both are about the text a person writes or reads as plain text (the Writing Area, the plain file text, the
//! raw editors), never about the application's own words. The fonts are **system fonts**, none bundled: the
//! style sheet names a stack for each. The line spacing is a factor on today's line height, so the default is
//! what the application always did.

/// The face the writing is set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WritingFont {
    Sans,
    Serif,
    /// What the Writing Area always used, so what it keeps using unless the user chooses.
    #[default]
    Mono,
}

impl WritingFont {
    /// The order the dialog lists them in.
    pub const ALL: [WritingFont; 3] = [WritingFont::Sans, WritingFont::Serif, WritingFont::Mono];

    /// What `data-writing-font` on the root says, and what the settings file keeps.
    pub const fn attr(self) -> &'static str {
        match self {
            WritingFont::Sans => "sans",
            WritingFont::Serif => "serif",
            WritingFont::Mono => "mono",
        }
    }

    pub fn from_attr(attr: &str) -> Option<WritingFont> {
        Self::ALL.into_iter().find(|f| f.attr() == attr)
    }

    /// The catalog key of its name.
    pub const fn name_key(self) -> &'static str {
        match self {
            WritingFont::Sans => "settings.font.sans",
            WritingFont::Serif => "settings.font.serif",
            WritingFont::Mono => "settings.font.mono",
        }
    }
}

/// How much room there is between lines of writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LineSpacing {
    /// Today's: 1.6 in the Writing Area, 1.65 in the plain file text.
    #[default]
    Normal,
    /// A quarter more.
    Relaxed,
    /// Half as much more.
    Loose,
}

impl LineSpacing {
    pub const ALL: [LineSpacing; 3] = [
        LineSpacing::Normal,
        LineSpacing::Relaxed,
        LineSpacing::Loose,
    ];

    pub const fn attr(self) -> &'static str {
        match self {
            LineSpacing::Normal => "normal",
            LineSpacing::Relaxed => "relaxed",
            LineSpacing::Loose => "loose",
        }
    }

    pub fn from_attr(attr: &str) -> Option<LineSpacing> {
        Self::ALL.into_iter().find(|s| s.attr() == attr)
    }

    pub const fn name_key(self) -> &'static str {
        match self {
            LineSpacing::Normal => "settings.spacing.normal",
            LineSpacing::Relaxed => "settings.spacing.relaxed",
            LineSpacing::Loose => "settings.spacing.loose",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LineSpacing, WritingFont};

    #[test]
    fn every_font_and_spacing_has_a_name_of_its_own_and_is_read_back_from_it() {
        for font in WritingFont::ALL {
            assert_eq!(WritingFont::from_attr(font.attr()), Some(font));
        }
        for spacing in LineSpacing::ALL {
            assert_eq!(LineSpacing::from_attr(spacing.attr()), Some(spacing));
        }
        let fonts: std::collections::BTreeSet<_> =
            WritingFont::ALL.iter().map(|f| f.attr()).collect();
        let spacings: std::collections::BTreeSet<_> =
            LineSpacing::ALL.iter().map(|s| s.attr()).collect();
        assert_eq!((fonts.len(), spacings.len()), (3, 3));
        for wrong in ["", "Sans", "monospace", "wide", "1.5", "tight"] {
            assert_eq!(WritingFont::from_attr(wrong), None, "{wrong}");
            assert_eq!(LineSpacing::from_attr(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_defaults_are_what_the_application_always_did() {
        assert_eq!(WritingFont::default(), WritingFont::Mono);
        assert_eq!(LineSpacing::default(), LineSpacing::Normal);
        assert_eq!(LineSpacing::ALL[0], LineSpacing::default());
    }

    #[test]
    fn the_keys_are_distinct() {
        let keys: std::collections::BTreeSet<_> = WritingFont::ALL
            .iter()
            .map(|f| f.name_key())
            .chain(LineSpacing::ALL.iter().map(|s| s.name_key()))
            .collect();
        assert_eq!(keys.len(), 6);
    }
}
