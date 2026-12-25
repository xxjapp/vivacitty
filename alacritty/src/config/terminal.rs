use std::error::Error;
use std::ops::RangeInclusive;

use log::{error, warn};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use toml::Value;

use alacritty_config::SerdeReplace;
use alacritty_config_derive::{ConfigDeserialize, SerdeReplace};
use alacritty_terminal::term::Osc52;
use alacritty_terminal::term::cell_width::CellWidths;
use unicode_width::UnicodeWidthChar;

use crate::config::LOG_TARGET_CONFIG;
use crate::config::ui_config::{Program, StringVisitor};

#[derive(ConfigDeserialize, Serialize, Default, Clone, Debug, PartialEq)]
pub struct Terminal {
    /// OSC52 support mode.
    pub osc52: SerdeOsc52,
    /// Path to a shell program to run on startup.
    pub shell: Option<Program>,
    /// Per-character cell width overrides.
    pub cell_widths: SerdeCellWidths,
}

#[derive(SerdeReplace, Serialize, Default, Copy, Clone, Debug, PartialEq)]
pub struct SerdeOsc52(pub Osc52);

impl<'de> Deserialize<'de> for SerdeOsc52 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = deserializer.deserialize_str(StringVisitor)?;
        Osc52::deserialize(Value::String(value)).map(SerdeOsc52).map_err(de::Error::custom)
    }
}

/// Cell width overrides and the user's entries they were created from.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct SerdeCellWidths {
    pub widths: CellWidths,
    entries: Vec<Value>,
}

impl<'de> Deserialize<'de> for SerdeCellWidths {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut entries = Vec::<Value>::deserialize(deserializer)?;

        // Skip invalid entries, keeping all valid ones.
        let mut widths = CellWidths::default();
        entries.retain(|value| match CellWidthEntry::deserialize(value.clone()) {
            Ok(entry) => match entry.apply(&mut widths) {
                Ok(()) => true,
                Err(err) => {
                    error!(target: LOG_TARGET_CONFIG, "Config error: cell_widths: {err}");
                    false
                },
            },
            Err(err) => {
                error!(target: LOG_TARGET_CONFIG, "Config error: cell_widths: {err}");
                false
            },
        });

        Ok(Self { widths, entries })
    }
}

impl SerdeReplace for SerdeCellWidths {
    fn replace(&mut self, value: Value) -> Result<(), Box<dyn Error>> {
        *self = Self::deserialize(value)?;
        Ok(())
    }
}

impl Serialize for SerdeCellWidths {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.entries.serialize(serializer)
    }
}

/// A single `[[terminal.cell_widths]]` entry.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct CellWidthEntry {
    width: u8,
    #[serde(default)]
    chars: String,
    #[serde(default)]
    ranges: Vec<String>,
}

impl CellWidthEntry {
    /// Validate the entry and add its overrides to `widths`.
    ///
    /// Nothing is added if any part of the entry is invalid.
    fn apply(self, widths: &mut CellWidths) -> Result<(), String> {
        if !matches!(self.width, 1 | 2) {
            return Err(format!("width must be 1 or 2, got {}; ignoring entry", self.width));
        }

        let mut ranges = Vec::with_capacity(self.chars.len() + self.ranges.len());
        for c in self.chars.chars() {
            ranges.push(c..=c);
        }
        for range in &self.ranges {
            ranges.push(parse_range(range).map_err(|err| format!("{err}; ignoring entry"))?);
        }

        for range in ranges {
            // Width overrides only apply to characters occupying one or two cells.
            if range.start() == range.end() && !matches!(range.start().width(), Some(1 | 2)) {
                warn!(
                    target: LOG_TARGET_CONFIG,
                    "Config warning: cell_widths: U+{:04X} is a control or zero-width character; \
                     ignoring it",
                    *range.start() as u32,
                );
                continue;
            }

            widths.insert(range, self.width);
        }

        Ok(())
    }
}

/// Parse a code point range like `U+2460-U+24FF` or a single code point like `U+2460`.
fn parse_range(range: &str) -> Result<RangeInclusive<char>, String> {
    let (start, end) = match range.split_once('-') {
        Some((start, end)) => (start, end),
        None => (range, range),
    };

    let start = parse_code_point(start.trim())
        .ok_or_else(|| format!("invalid range \"{range}\", expected \"U+XXXX-U+YYYY\""))?;
    let end = parse_code_point(end.trim())
        .ok_or_else(|| format!("invalid range \"{range}\", expected \"U+XXXX-U+YYYY\""))?;

    if start > end {
        return Err(format!("invalid range \"{range}\", start is greater than end"));
    }

    Ok(start..=end)
}

/// Parse a code point like `U+2460`.
fn parse_code_point(code_point: &str) -> Option<char> {
    let hex = code_point.strip_prefix("U+").or_else(|| code_point.strip_prefix("u+"))?;
    if hex.is_empty() || hex.len() > 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(toml: &str) -> CellWidths {
        let value: Value = toml::from_str(toml).unwrap();
        SerdeCellWidths::deserialize(value["cell_widths"].clone()).unwrap().widths
    }

    #[test]
    fn chars_and_ranges() {
        let widths = parse(
            r#"
            [[cell_widths]]
            width = 2
            chars = "①②"
            ranges = ["U+2776-U+2793", "U+24EA"]
            "#,
        );

        assert_eq!(widths.width('①'), Some(2));
        assert_eq!(widths.width('②'), Some(2));
        assert_eq!(widths.width('③'), Some(1));
        assert_eq!(widths.width('\u{2780}'), Some(2));
        assert_eq!(widths.width('\u{24ea}'), Some(2));
        assert_eq!(widths.width('─'), Some(1));
    }

    #[test]
    fn ascii_chars_and_ranges_are_equivalent() {
        let chars = parse("[[cell_widths]]\nwidth = 2\nchars = \"A①\"");
        let ranges = parse("[[cell_widths]]\nwidth = 2\nranges = [\"U+0041\", \"U+2460\"]");

        for c in ['A', 'B', '①', '②'] {
            assert_eq!(chars.width(c), ranges.width(c), "{c}");
        }
        assert_eq!(chars.width('A'), Some(2));
        assert_eq!(chars.width('B'), Some(1));
    }

    #[test]
    fn later_entry_wins() {
        let widths = parse(
            r#"
            [[cell_widths]]
            width = 2
            ranges = ["U+2460-U+24FF"]

            [[cell_widths]]
            width = 1
            chars = "⑤"
            "#,
        );

        assert_eq!(widths.width('④'), Some(2));
        assert_eq!(widths.width('⑤'), Some(1));
    }

    #[test]
    fn invalid_entries_are_ignored() {
        let widths = parse(
            r#"
            [[cell_widths]]
            width = 3
            chars = "①"

            [[cell_widths]]
            width = 2
            ranges = ["2460-24FF"]

            [[cell_widths]]
            width = 2
            chars = "③"
            ranges = ["U+24FF-U+2460"]

            [[cell_widths]]
            width = 2
            chars = "④"
            "#,
        );

        assert_eq!(widths.width('①'), Some(1));
        assert_eq!(widths.width('②'), Some(1));
        assert_eq!(widths.width('③'), Some(1));
        assert_eq!(widths.width('④'), Some(2));
    }

    #[test]
    fn zero_width_chars_are_skipped() {
        let widths = parse("[[cell_widths]]\nwidth = 2\nchars = \"\\u0301①\"");

        assert_eq!(widths.width('\u{301}'), Some(0));
        assert_eq!(widths.width('①'), Some(2));
    }

    #[test]
    fn parse_ranges() {
        assert_eq!(parse_range("U+2460-U+24FF"), Ok('\u{2460}'..='\u{24ff}'));
        assert_eq!(parse_range("U+2460"), Ok('\u{2460}'..='\u{2460}'));
        assert_eq!(parse_range("u+2460 - u+2461"), Ok('\u{2460}'..='\u{2461}'));
        assert!(parse_range("2460").is_err());
        assert!(parse_range("U+D800").is_err());
        assert!(parse_range("U+110000").is_err());
        assert!(parse_range("U+24FF-U+2460").is_err());
    }
}
