//! RFC-080 §5.1, §11.1: the size of the text, as a percent of the system's own.
//!
//! **A size is offered only if the layout check passes at it, in the whole matrix** (RFC-080 §15.14: 0 findings in every view, both
//! languages and all four windows, 1080x720 down to 540x360). 100, 125, 150, 175 and 200 % pass. Any other number is not a
//! `TextSize`: a value of it in a settings file is a wrong value, not a size to try. The layout check holds this list to
//! what it measures.

/// One of the sizes offered. It cannot hold a size that is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextSize(u16);

impl TextSize {
    /// The sizes, smallest first. The dialog offers exactly these.
    pub const OFFERED: [TextSize; 5] = [
        TextSize(100),
        TextSize(125),
        TextSize(150),
        TextSize(175),
        TextSize(200),
    ];

    /// What the page is at when nothing was chosen: the size the application has always had.
    pub const NORMAL: TextSize = TextSize(100);

    /// The size for a percent, if it is offered.
    pub fn from_percent(percent: i64) -> Option<TextSize> {
        Self::OFFERED
            .into_iter()
            .find(|size| i64::from(size.0) == percent)
    }

    /// The percent of the system's text size: `html { font-size: <this>% }`.
    pub fn percent(self) -> u16 {
        self.0
    }

    /// The next size up, if there is one (RFC-081 §12.1: each press is one step of the sizes RFC-080 offers).
    pub fn larger(self) -> Option<TextSize> {
        Self::OFFERED.into_iter().find(|size| size.0 > self.0)
    }

    /// The next size down, if there is one.
    pub fn smaller(self) -> Option<TextSize> {
        Self::OFFERED.into_iter().rev().find(|size| size.0 < self.0)
    }

    /// The catalog key of the size's name.
    pub fn name_key(self) -> &'static str {
        match self.0 {
            125 => "settings.text_size.large",
            150 => "settings.text_size.larger",
            175 => "settings.text_size.even_larger",
            200 => "settings.text_size.largest",
            _ => "settings.text_size.normal",
        }
    }
}

impl Default for TextSize {
    fn default() -> Self {
        Self::NORMAL
    }
}

/// RFC-080 §15.1 item 3: a window is **narrow** when it is narrower than this many `rem`: the Document Map (16.25) and the Writing
/// Area's least width (28, about 55 characters). In a narrow window the Map is a panel over the Writing Area and not a column
/// beside it. A length in `rem`, so that the text size moves it with everything else.
pub const NARROW_BELOW_REM: f64 = 44.25;

/// The rule, for a window `width_px` wide (CSS pixels) with a root font size of `root_px`: the one the page script asks (it divides the
/// same way), and the one the layout check applies to the window it draws, so that the two cannot differ.
pub fn is_narrow(width_px: f64, root_px: f64) -> bool {
    root_px > 0.0 && width_px / root_px < NARROW_BELOW_REM
}

impl TextSize {
    /// The root's font size in CSS pixels at this size, when the system's own is the usual 16 px.
    pub fn root_px(self) -> f64 {
        16.0 * f64::from(self.0) / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::{NARROW_BELOW_REM, TextSize, is_narrow};

    /// RFC-080 §15.1 item 3: "At 100 % that is 708 px, at 150 % 1062 px."
    #[test]
    fn narrow_is_narrower_than_44_25_rem() {
        assert_eq!(NARROW_BELOW_REM, 44.25);
        let size = |p| TextSize::from_percent(p).unwrap();
        assert_eq!(44.25 * size(100).root_px(), 708.0);
        assert_eq!(44.25 * size(150).root_px(), 1062.0);
        assert!(is_narrow(707.0, size(100).root_px()));
        assert!(!is_narrow(708.0, size(100).root_px()));
        assert!(is_narrow(1061.0, size(150).root_px()));
        assert!(!is_narrow(1062.0, size(150).root_px()));
        assert!(
            !is_narrow(1080.0, size(150).root_px()),
            "the default window stays two-pane up to 150 %"
        );
        assert!(is_narrow(1080.0, 16.0 * 1.75), "and is narrow at 175 %");
        assert!(is_narrow(1080.0, 16.0 * 2.0), "and at 200 %");
        assert!(!is_narrow(1.0, 0.0), "no root size, no answer");
    }

    #[test]
    fn only_the_sizes_that_fit_are_sizes() {
        for percent in [100, 125, 150, 175, 200] {
            assert_eq!(
                TextSize::from_percent(percent).map(TextSize::percent),
                Some(percent as u16)
            );
        }
        for held in [
            0,
            50,
            99,
            101,
            124,
            176,
            199,
            201,
            225,
            250,
            300,
            -100,
            i64::MAX,
        ] {
            assert_eq!(TextSize::from_percent(held), None, "{held}");
        }
    }

    #[test]
    fn the_sizes_are_listed_smallest_first_and_normal_is_the_first() {
        let sizes = TextSize::OFFERED;
        assert!(sizes.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(TextSize::default(), sizes[0]);
        assert_eq!(TextSize::NORMAL.percent(), 100);
    }

    #[test]
    fn each_size_has_a_name_of_its_own() {
        let keys: std::collections::BTreeSet<_> =
            TextSize::OFFERED.iter().map(|s| s.name_key()).collect();
        assert_eq!(keys.len(), TextSize::OFFERED.len());
    }
}
