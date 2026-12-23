//! Module `editor_core::layout_map::tab_map`.
//!
//! Domain responsibility: reversible expansion of hard tab characters into
//! variable visual column widths aligned to `tab_size` stops for rendering and
//! pointer hit-testing.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Indentation and tab-stop settings for a document buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabConfig {
    pub tab_size: usize,
    pub insert_spaces: bool,
}

impl Default for TabConfig {
    fn default() -> Self {
        Self {
            tab_size: 4,
            insert_spaces: true,
        }
    }
}

/// Converts between logical char/byte columns and expanded visual tab columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabMap {
    config: TabConfig,
}

impl TabMap {
    /// Creates a validated tab mapper (`tab_size` must be between 1 and 32).
    pub fn new(config: TabConfig) -> Result<Self> {
        if config.tab_size == 0 || config.tab_size > 32 {
            return Err(EditorCoreError::InvalidState(format!(
                "tab_size must be within 1..=32 (got {})",
                config.tab_size
            )));
        }
        debug!(target: "editor_core", tab_size = config.tab_size, "initialized TabMap");
        Ok(Self { config })
    }

    /// Computes total expanded visual width of `line` (ignoring trailing `\r`/`\n`).
    #[must_use]
    pub fn visual_width(&self, line: &str) -> usize {
        let mut col = 0usize;
        for ch in line.chars() {
            if ch == '\n' || ch == '\r' {
                break;
            }
            if ch == '\t' {
                let step = self.config.tab_size - (col % self.config.tab_size);
                col = col.saturating_add(step);
            } else {
                col = col.saturating_add(1);
            }
        }
        col
    }

    /// Converts a zero-based logical `char_col` into its expanded visual column.
    #[must_use]
    pub fn char_to_visual_col(&self, line: &str, char_col: usize) -> usize {
        let mut visual = 0usize;
        for (idx, ch) in line.chars().enumerate() {
            if idx >= char_col || ch == '\n' || ch == '\r' {
                break;
            }
            if ch == '\t' {
                let step = self.config.tab_size - (visual % self.config.tab_size);
                visual = visual.saturating_add(step);
            } else {
                visual = visual.saturating_add(1);
            }
        }
        visual
    }

    /// Maps a visual pointer column back to the nearest logical character column
    /// using midpoint rounding for wide tab stops.
    #[must_use]
    pub fn visual_to_char_col(&self, line: &str, target_visual: usize) -> usize {
        let mut visual = 0usize;
        let mut char_idx = 0usize;
        for ch in line.chars() {
            if ch == '\n' || ch == '\r' {
                break;
            }
            let width = if ch == '\t' {
                self.config.tab_size - (visual % self.config.tab_size)
            } else {
                1
            };
            let midpoint = visual + width / 2;
            if target_visual <= midpoint {
                return char_idx;
            }
            visual = visual.saturating_add(width);
            char_idx = char_idx.saturating_add(1);
            if target_visual < visual {
                return char_idx;
            }
        }
        char_idx
    }

    /// Expands all `\t` characters in `line` into space padding aligned to `tab_size`.
    #[must_use]
    pub fn expand_line(&self, line: &str) -> String {
        let mut out = String::with_capacity(line.len());
        let mut visual = 0usize;
        for ch in line.chars() {
            if ch == '\t' {
                let step = self.config.tab_size - (visual % self.config.tab_size);
                for _ in 0..step {
                    out.push(' ');
                }
                visual = visual.saturating_add(step);
            } else {
                out.push(ch);
                if ch == '\n' {
                    visual = 0;
                } else {
                    visual = visual.saturating_add(1);
                }
            }
        }
        out
    }

    /// Produces the string inserted when the user presses `Tab` at `visual_col`.
    #[must_use]
    pub fn indent_unit_at(&self, visual_col: usize) -> String {
        if !self.config.insert_spaces {
            return "\t".to_owned();
        }
        let spaces = self.config.tab_size - (visual_col % self.config.tab_size);
        " ".repeat(spaces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_tabs_and_rounds_pointer_hits() -> Result<()> {
        let map = TabMap::new(TabConfig {
            tab_size: 4,
            insert_spaces: true,
        })?;
        let line = "\tfoo\tbar";
        // '\t' -> cols 0..4, "foo" -> cols 4..7, '\t' -> cols 7..8, "bar" -> cols 8..11.
        assert_eq!(map.visual_width(line), 11);
        assert_eq!(map.char_to_visual_col(line, 1), 4);
        assert_eq!(map.char_to_visual_col(line, 4), 7);
        assert_eq!(map.char_to_visual_col(line, 5), 8);

        assert_eq!(map.visual_to_char_col(line, 1), 0);
        assert_eq!(map.visual_to_char_col(line, 3), 1);
        assert_eq!(map.expand_line("a\tb"), "a   b");
        assert_eq!(map.indent_unit_at(1), "   ");
        Ok(())
    }
}
