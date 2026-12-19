//! RFC-080 §5.1, §5.3, §11.1.4: the colors, as the user chooses them and as the page uses them.
//!
//! A **choice** is what the user picked in Settings; a **palette** is one of the four sets of colors the
//! style sheet holds. "The same as my computer" is a choice, not a palette: it is whichever palette the
//! computer's own settings ask for (`prefers-color-scheme`, `prefers-contrast: more`), which only the page
//! can know, and tells the application ([`Palette`]).

/// One of the four sets of colors. `Dark` and `Light` are today's two looks; the high-contrast ones are 7:1
/// for text (WCAG 1.4.6), where the others are 4.5:1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Palette {
    Light,
    Dark,
    LightHigh,
    DarkHigh,
}

impl Palette {
    pub const ALL: [Palette; 4] = [
        Palette::Light,
        Palette::Dark,
        Palette::LightHigh,
        Palette::DarkHigh,
    ];

    /// The name the style sheet knows it by: `[data-colors="…"]`.
    pub const fn attr(self) -> &'static str {
        match self {
            Palette::Light => "light",
            Palette::Dark => "dark",
            Palette::LightHigh => "light-high",
            Palette::DarkHigh => "dark-high",
        }
    }

    pub fn from_attr(attr: &str) -> Option<Palette> {
        Self::ALL.into_iter().find(|p| p.attr() == attr)
    }

    /// The catalog key of its name: "Light", "Dark", "Light, high contrast", "Dark, high contrast".
    pub const fn name_key(self) -> &'static str {
        match self {
            Palette::Light => "settings.colors.light",
            Palette::Dark => "settings.colors.dark",
            Palette::LightHigh => "settings.colors.light_high",
            Palette::DarkHigh => "settings.colors.dark_high",
        }
    }
}

/// What the user chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Colors {
    /// No palette is chosen: the computer's own settings decide.
    #[default]
    Computer,
    Chosen(Palette),
}

impl Colors {
    /// Every choice, in the order the dialog lists them.
    pub const ALL: [Colors; 5] = [
        Colors::Computer,
        Colors::Chosen(Palette::Light),
        Colors::Chosen(Palette::Dark),
        Colors::Chosen(Palette::LightHigh),
        Colors::Chosen(Palette::DarkHigh),
    ];

    /// What `data-colors` on the root says: a palette's name, or `computer`.
    pub const fn attr(self) -> &'static str {
        match self {
            Colors::Computer => "computer",
            Colors::Chosen(palette) => palette.attr(),
        }
    }

    pub fn from_attr(attr: &str) -> Option<Colors> {
        Self::ALL.into_iter().find(|c| c.attr() == attr)
    }

    /// The palette in use, given the one the computer asks for.
    pub const fn palette(self, computer: Palette) -> Palette {
        match self {
            Colors::Computer => computer,
            Colors::Chosen(palette) => palette,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Colors, Palette};

    #[test]
    fn every_choice_has_a_name_of_its_own_and_is_read_back_from_it() {
        let names: std::collections::BTreeSet<_> = Colors::ALL.iter().map(|c| c.attr()).collect();
        assert_eq!(names.len(), Colors::ALL.len());
        for choice in Colors::ALL {
            assert_eq!(Colors::from_attr(choice.attr()), Some(choice));
        }
        for wrong in ["", "Light", "blue", "light_high", "system", "auto"] {
            assert_eq!(Colors::from_attr(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_computer_is_first_and_the_default_and_a_palette_is_never_computer() {
        assert_eq!(Colors::ALL[0], Colors::Computer);
        assert_eq!(Colors::default(), Colors::Computer);
        assert!(Palette::ALL.iter().all(|p| p.attr() != "computer"));
        assert_eq!(Palette::from_attr("computer"), None);
    }

    #[test]
    fn the_computer_is_whatever_it_asks_for_and_a_choice_is_itself() {
        for computer in Palette::ALL {
            assert_eq!(Colors::Computer.palette(computer), computer);
            for chosen in Palette::ALL {
                assert_eq!(Colors::Chosen(chosen).palette(computer), chosen);
            }
        }
    }

    #[test]
    fn each_palette_is_named_in_the_catalog_by_a_key_of_its_own() {
        let keys: std::collections::BTreeSet<_> =
            Palette::ALL.iter().map(|p| p.name_key()).collect();
        assert_eq!(keys.len(), 4);
    }
}
