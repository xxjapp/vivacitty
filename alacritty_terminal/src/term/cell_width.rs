//! User-configurable cell width overrides for individual characters.

use std::ops::RangeInclusive;

use unicode_width::UnicodeWidthChar;

/// Table of characters whose cell width is overridden.
///
/// Characters without an override keep their Unicode width. Only characters that already occupy
/// one or two cells can be overridden; control and zero-width characters are never affected.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CellWidths {
    /// Sorted, non-overlapping code point ranges with their width.
    ranges: Vec<(u32, u32, u8)>,

    /// Whether any override covers an ASCII character.
    has_ascii: bool,
}

impl CellWidths {
    /// Create an empty table.
    pub const fn new() -> Self {
        Self { ranges: Vec::new(), has_ascii: false }
    }

    /// Override the width of all characters in `range`.
    ///
    /// Later calls take precedence over earlier ones for overlapping ranges.
    pub fn insert(&mut self, range: RangeInclusive<char>, width: u8) {
        let (start, end) = (*range.start() as u32, *range.end() as u32);
        if start > end {
            return;
        }

        let mut ranges = Vec::with_capacity(self.ranges.len() + 2);
        for &(s, e, w) in &self.ranges {
            if e < start || s > end {
                ranges.push((s, e, w));
                continue;
            }

            // Keep the parts of the existing range outside of the new one.
            if s < start {
                ranges.push((s, start - 1, w));
            }
            if e > end {
                ranges.push((end + 1, e, w));
            }
        }
        ranges.push((start, end, width));
        ranges.sort_unstable_by_key(|&(s, ..)| s);

        self.has_ascii = ranges.first().is_some_and(|&(s, ..)| s < 0x80);
        self.ranges = ranges;
    }

    /// Check whether no overrides are configured.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Number of cells occupied by `c`, or `None` for control characters.
    #[inline]
    pub fn width(&self, c: char) -> Option<usize> {
        let width = c.width();

        // Fast path for the common case without any relevant override.
        if self.ranges.is_empty() || (c.is_ascii() && !self.has_ascii) {
            return width;
        }

        match width {
            Some(1 | 2) => Some(self.lookup(c).map_or(width.unwrap(), usize::from)),
            _ => width,
        }
    }

    /// Find the override for `c`.
    fn lookup(&self, c: char) -> Option<u8> {
        let c = c as u32;
        let index = self.ranges.partition_point(|&(_, e, _)| e < c);
        self.ranges.get(index).filter(|&&(s, ..)| s <= c).map(|&(.., w)| w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_uses_unicode_width() {
        let widths = CellWidths::default();
        assert_eq!(widths.width('a'), Some(1));
        assert_eq!(widths.width('①'), Some(1));
        assert_eq!(widths.width('汉'), Some(2));
        assert_eq!(widths.width('\u{301}'), Some(0));
        assert_eq!(widths.width('\x07'), None);
    }

    #[test]
    fn widen_and_narrow() {
        let mut widths = CellWidths::default();
        widths.insert('\u{2460}'..='\u{24ff}', 2);
        widths.insert('汉'..='汉', 1);

        assert_eq!(widths.width('①'), Some(2));
        assert_eq!(widths.width('⑳'), Some(2));
        assert_eq!(widths.width('─'), Some(1));
        assert_eq!(widths.width('汉'), Some(1));
        assert_eq!(widths.width('字'), Some(2));
        assert_eq!(widths.width('a'), Some(1));
    }

    #[test]
    fn later_overrides_earlier() {
        let mut widths = CellWidths::default();
        widths.insert('\u{2460}'..='\u{24ff}', 2);
        widths.insert('\u{2470}'..='\u{2475}', 1);

        assert_eq!(widths.width('\u{246f}'), Some(2));
        assert_eq!(widths.width('\u{2470}'), Some(1));
        assert_eq!(widths.width('\u{2475}'), Some(1));
        assert_eq!(widths.width('\u{2476}'), Some(2));

        widths.insert('\u{2460}'..='\u{24ff}', 2);
        assert_eq!(widths.width('\u{2470}'), Some(2));
    }

    #[test]
    fn ascii_override() {
        let mut widths = CellWidths::default();
        widths.insert('①'..='①', 2);
        assert_eq!(widths.width('A'), Some(1));

        widths.insert('A'..='A', 2);
        assert_eq!(widths.width('A'), Some(2));
        assert_eq!(widths.width('B'), Some(1));
        assert_eq!(widths.width('①'), Some(2));
    }

    #[test]
    fn control_and_zero_width_are_ignored() {
        let mut widths = CellWidths::default();
        widths.insert('\0'..='\u{10ffff}', 2);

        assert_eq!(widths.width('\x07'), None);
        assert_eq!(widths.width('\u{301}'), Some(0));
        assert_eq!(widths.width('a'), Some(2));
    }
}
