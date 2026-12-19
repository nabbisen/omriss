//! RFC-080 §5.1, §11.1: the size of the text, as a percent of the system's own.
//!
//! **A size is offered only if the layout check passes at it** in the default window at an operating system
//! factor of 1, 1.25 and 1.5 (§11.1.1, §12). 100, 125 and 150 % pass; 175 and 200 % do not (the two-pane
//! layout at those sizes is §5.6's, 0.20.0), so they are *not* a `TextSize`: a value of them in a settings
//! file is a wrong value, not a size to try. The layout check holds this list to what it measures, both ways.

/// One of the sizes offered. It cannot hold a size that is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextSize(u16);

impl TextSize {
    /// The sizes, smallest first. The dialog offers exactly these.
    pub const OFFERED: [TextSize; 3] = [TextSize(100), TextSize(125), TextSize(150)];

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
            _ => "settings.text_size.normal",
        }
    }
}

impl Default for TextSize {
    fn default() -> Self {
        Self::NORMAL
    }
}

#[cfg(test)]
mod tests {
    use super::TextSize;

    #[test]
    fn only_the_sizes_that_fit_are_sizes() {
        for percent in [100, 125, 150] {
            assert_eq!(
                TextSize::from_percent(percent).map(TextSize::percent),
                Some(percent as u16)
            );
        }
        for held in [0, 50, 99, 101, 124, 175, 200, 300, -100, i64::MAX] {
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
