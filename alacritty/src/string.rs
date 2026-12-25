use std::cmp::Ordering;
use std::iter::Skip;
use std::str::Chars;
#[cfg(not(test))]
use std::sync::RwLock;

use alacritty_terminal::term::cell_width::CellWidths;
use unicode_width::UnicodeWidthChar;

/// Cell width overrides for text drawn outside of the terminal grid.
///
/// The terminal grid stores the width of each character when it is written, while text like the
/// search bar, preedit or message bar is laid out and drawn on every frame. Both need to agree on
/// the width of every character, so this mirrors `terminal.cell_widths` of the loaded config.
#[cfg(not(test))]
static CELL_WIDTHS: RwLock<CellWidths> = RwLock::new(CellWidths::new());

// Tests run on separate threads, so a thread local keeps their overrides isolated.
#[cfg(test)]
thread_local! {
    static CELL_WIDTHS: std::cell::RefCell<CellWidths> =
        const { std::cell::RefCell::new(CellWidths::new()) };
}

/// Update the cell width overrides used for text drawn outside of the terminal grid.
pub fn set_cell_widths(widths: CellWidths) {
    #[cfg(not(test))]
    {
        *CELL_WIDTHS.write().unwrap_or_else(|err| err.into_inner()) = widths;
    }
    #[cfg(test)]
    CELL_WIDTHS.with_borrow_mut(|cell_widths| *cell_widths = widths);
}

/// Number of cells occupied by `c` in text drawn outside of the terminal grid.
///
/// Fixed interface text like labels, buttons and the shortener is ASCII or `…` and is drawn
/// without spacers, so overrides are never applied to these characters outside of the grid.
pub fn cell_width(c: char) -> Option<usize> {
    if c.is_ascii() || c == '…' {
        return c.width();
    }

    #[cfg(not(test))]
    {
        CELL_WIDTHS.read().unwrap_or_else(|err| err.into_inner()).width(c)
    }
    #[cfg(test)]
    CELL_WIDTHS.with_borrow(|cell_widths| cell_widths.width(c))
}

/// Install the overrides used by the cell width tests on the current thread.
#[cfg(test)]
pub fn set_test_cell_widths() {
    let mut widths = CellWidths::default();
    widths.insert('①'..='②', 2);
    widths.insert('汉'..='汉', 1);
    widths.insert('S'..='S', 2);
    widths.insert('X'..='X', 2);
    widths.insert('…'..='…', 2);
    set_cell_widths(widths);
}

/// The action performed by [`StrShortener`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAction {
    /// Yield a spacer.
    Spacer,
    /// Terminate state reached.
    Terminate,
    /// Yield a shortener.
    Shortener,
    /// Yield a character.
    Char,
}

/// The direction which we should shorten.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShortenDirection {
    /// Shorten to the start of the string.
    Left,

    /// Shorten to the end of the string.
    Right,
}

/// Iterator that yield shortened version of the text.
pub struct StrShortener<'a> {
    chars: Skip<Chars<'a>>,
    accumulated_len: usize,
    max_width: usize,
    direction: ShortenDirection,
    shortener: Option<char>,
    text_action: TextAction,
}

impl<'a> StrShortener<'a> {
    pub fn new(
        text: &'a str,
        max_width: usize,
        direction: ShortenDirection,
        mut shortener: Option<char>,
    ) -> Self {
        if text.is_empty() {
            // If we don't have any text don't produce a shortener for it.
            let _ = shortener.take();
        }

        if direction == ShortenDirection::Right {
            return Self {
                #[allow(clippy::iter_skip_zero)]
                chars: text.chars().skip(0),
                accumulated_len: 0,
                text_action: TextAction::Char,
                max_width,
                direction,
                shortener,
            };
        }

        let mut offset = 0;
        let mut current_len = 0;

        let mut iter = text.chars().rev().enumerate();

        while let Some((idx, ch)) = iter.next() {
            let ch_width = cell_width(ch).unwrap_or(1);
            current_len += ch_width;

            match current_len.cmp(&max_width) {
                // We can only be here if we've faced wide character or we've already
                // handled equality situation. Anyway, break.
                Ordering::Greater => break,
                Ordering::Equal => {
                    if shortener.is_some() && iter.clone().next().is_some() {
                        // We have one more character after, shortener will accumulate for
                        // the `current_len`.
                        break;
                    } else {
                        // The match is exact, consume shortener.
                        let _ = shortener.take();
                    }
                },
                Ordering::Less => (),
            }

            offset = idx + 1;
        }

        // Skip everything before the kept suffix. The reverse scan above may have consumed the
        // character which did not fit, so count the characters of the full text instead.
        let num_chars = text.chars().count();
        let skip_chars = num_chars - offset;

        let text_action = if current_len < max_width || shortener.is_none() {
            TextAction::Char
        } else {
            TextAction::Shortener
        };

        let chars = text.chars().skip(skip_chars);

        Self { chars, accumulated_len: 0, text_action, max_width, direction, shortener }
    }
}

impl Iterator for StrShortener<'_> {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        match self.text_action {
            TextAction::Spacer => {
                self.text_action = TextAction::Char;
                Some(' ')
            },
            TextAction::Terminate => {
                // We've reached the termination state.
                None
            },
            TextAction::Shortener => {
                // When we shorten from the left we yield the shortener first and process the rest.
                self.text_action = if self.direction == ShortenDirection::Left {
                    TextAction::Char
                } else {
                    TextAction::Terminate
                };

                // Consume the shortener to avoid yielding it later when shortening left.
                self.shortener.take()
            },
            TextAction::Char => {
                let ch = self.chars.next()?;
                let ch_width = cell_width(ch).unwrap_or(1);

                // Advance width.
                self.accumulated_len += ch_width;

                if self.accumulated_len > self.max_width {
                    self.text_action = TextAction::Terminate;
                    return self.shortener;
                } else if self.accumulated_len == self.max_width && self.shortener.is_some() {
                    // Check if we have a next char.
                    let has_next = self.chars.clone().next().is_some();

                    // We should terminate after that.
                    self.text_action = TextAction::Terminate;

                    return has_next.then(|| self.shortener.unwrap()).or(Some(ch));
                }

                // Add a spacer for wide character.
                if ch_width == 2 {
                    self.text_action = TextAction::Spacer;
                }

                Some(ch)
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_shortened_with_shortener() {
        let s = "Hello";
        let len = s.chars().count();
        assert_eq!(
            "",
            StrShortener::new("", 1, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".",
            StrShortener::new(s, 1, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".",
            StrShortener::new(s, 1, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            "H.",
            StrShortener::new(s, 2, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".o",
            StrShortener::new(s, 2, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            s,
            &StrShortener::new(s, len * 2, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            s,
            &StrShortener::new(s, len * 2, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        let s = "ちはP";
        let len = 2 + 2 + 1;
        assert_eq!(
            ".",
            &StrShortener::new(s, 1, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            &".",
            &StrShortener::new(s, 1, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".",
            &StrShortener::new(s, 2, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".P",
            &StrShortener::new(s, 2, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            "ち .",
            &StrShortener::new(s, 3, ShortenDirection::Right, Some('.')).collect::<String>()
        );

        assert_eq!(
            ".P",
            &StrShortener::new(s, 3, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            "ち は P",
            &StrShortener::new(s, len * 2, ShortenDirection::Left, Some('.')).collect::<String>()
        );

        assert_eq!(
            "ち は P",
            &StrShortener::new(s, len * 2, ShortenDirection::Right, Some('.')).collect::<String>()
        );
    }

    #[test]
    fn into_shortened_without_shortener() {
        let s = "Hello";
        assert_eq!("", StrShortener::new("", 1, ShortenDirection::Left, None).collect::<String>());

        assert_eq!(
            "H",
            &StrShortener::new(s, 1, ShortenDirection::Right, None).collect::<String>()
        );

        assert_eq!("o", &StrShortener::new(s, 1, ShortenDirection::Left, None).collect::<String>());

        assert_eq!(
            "He",
            &StrShortener::new(s, 2, ShortenDirection::Right, None).collect::<String>()
        );

        assert_eq!(
            "lo",
            &StrShortener::new(s, 2, ShortenDirection::Left, None).collect::<String>()
        );

        assert_eq!(
            &s,
            &StrShortener::new(s, s.len(), ShortenDirection::Right, None).collect::<String>()
        );

        assert_eq!(
            &s,
            &StrShortener::new(s, s.len(), ShortenDirection::Left, None).collect::<String>()
        );

        let s = "こJんにちはP";
        let len = 2 + 1 + 2 + 2 + 2 + 2 + 1;
        assert_eq!("", &StrShortener::new(s, 1, ShortenDirection::Right, None).collect::<String>());

        assert_eq!("P", &StrShortener::new(s, 1, ShortenDirection::Left, None).collect::<String>());

        assert_eq!(
            "こ ",
            &StrShortener::new(s, 2, ShortenDirection::Right, None).collect::<String>()
        );

        assert_eq!("P", &StrShortener::new(s, 2, ShortenDirection::Left, None).collect::<String>());

        assert_eq!(
            "こ J",
            &StrShortener::new(s, 3, ShortenDirection::Right, None).collect::<String>()
        );

        assert_eq!(
            "は P",
            &StrShortener::new(s, 3, ShortenDirection::Left, None).collect::<String>()
        );

        assert_eq!(
            "こ Jん に ち は P",
            &StrShortener::new(s, len, ShortenDirection::Left, None).collect::<String>()
        );

        assert_eq!(
            "こ Jん に ち は P",
            &StrShortener::new(s, len, ShortenDirection::Right, None).collect::<String>()
        );
    }

    #[test]
    fn left_shortener_keeps_latest_chars_after_wide_char() {
        // Upstream bug for any wide character: the char crossing the limit was counted as kept.
        assert_eq!(
            StrShortener::new("汉a", 2, ShortenDirection::Left, Some('…')).collect::<String>(),
            "…a"
        );
        assert_eq!(
            StrShortener::new("字汉a", 3, ShortenDirection::Left, Some('…')).collect::<String>(),
            "…a"
        );
        assert_eq!(
            StrShortener::new("汉ab", 2, ShortenDirection::Left, None).collect::<String>(),
            "ab"
        );

        // The same applies to characters widened by cell width overrides.
        set_test_cell_widths();
        assert_eq!(
            StrShortener::new("①a", 2, ShortenDirection::Left, Some('…')).collect::<String>(),
            "…a"
        );
        assert_eq!(
            StrShortener::new("x①ab", 3, ShortenDirection::Left, Some('…')).collect::<String>(),
            "…ab"
        );
    }

    #[test]
    fn fixed_interface_chars_ignore_overrides() {
        set_test_cell_widths();

        // Labels like "Search: " and the close button "[X]" are drawn without spacers.
        assert_eq!(cell_width('S'), Some(1));
        assert_eq!(cell_width('X'), Some(1));
        assert_eq!(cell_width('…'), Some(1));
        assert_eq!(cell_width('①'), Some(2));
    }

    #[test]
    fn shortener_follows_cell_widths() {
        set_test_cell_widths();

        // A widened character is followed by a spacer, which the renderer skips.
        assert_eq!(cell_width('①'), Some(2));
        for direction in [ShortenDirection::Left, ShortenDirection::Right] {
            assert_eq!(StrShortener::new("①a", 10, direction, None).collect::<String>(), "① a");
        }

        // A narrowed character has no spacer, so the following character is drawn.
        assert_eq!(cell_width('汉'), Some(1));
        for direction in [ShortenDirection::Left, ShortenDirection::Right] {
            assert_eq!(StrShortener::new("汉a", 10, direction, None).collect::<String>(), "汉a");
        }

        // Shortening counts the configured width.
        assert_eq!(
            StrShortener::new("①ab", 3, ShortenDirection::Right, Some('.')).collect::<String>(),
            "① ."
        );
        assert_eq!(
            StrShortener::new("汉ab", 3, ShortenDirection::Right, Some('.')).collect::<String>(),
            "汉ab"
        );
    }
}
