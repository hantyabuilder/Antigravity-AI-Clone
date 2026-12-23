//! Module `terminal_pty::grid::grid_types`.
//!
//! Domain responsibility: terminal cell attributes (RGB/indexed colors, SGR
//! style flags), viewport coordinates, scrollback capacity limits, and selection
//! range representations for the GPU terminal grid.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};

/// Terminal foreground or background color specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalColor {
    #[default]
    Default,
    Indexed(u8),
    Rgb { r: u8, g: u8, b: u8 },
}

/// Bitflag-free SGR visual styling attributes attached to each terminal cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CellAttributes {
    pub fg: TerminalColor,
    pub bg: TerminalColor,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
    pub dim: bool,
}

/// Single Unicode grapheme cell inside the active terminal viewport or scrollback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCell {
    pub ch: char,
    pub width: u8,
    pub attrs: CellAttributes,
}

impl Default for GridCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            width: 1,
            attrs: CellAttributes::default(),
        }
    }
}

/// Terminal viewport dimensions and scrollback buffer retention bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridDimensions {
    pub cols: u16,
    pub rows: u16,
    pub max_scrollback_lines: usize,
}

impl Default for GridDimensions {
    fn default() -> Self {
        Self {
            cols: 120,
            rows: 36,
            max_scrollback_lines: 10_000,
        }
    }
}

impl GridDimensions {
    /// Validates non-zero viewport columns and rows.
    pub fn validate(self) -> Result<()> {
        if self.cols == 0 || self.rows == 0 {
            return Err(TerminalPtyError::InvalidState(
                "terminal grid cols and rows must be > 0".to_owned(),
            ));
        }
        Ok(())
    }

    /// Total visible cell slots (`cols * rows`).
    #[must_use]
    pub const fn cell_count(self) -> usize {
        (self.cols as usize).saturating_mul(self.rows as usize)
    }
}

/// Viewport or scrollback point addressed by signed line index and 0-based column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct GridPoint {
    pub line: i64,
    pub col: u16,
}

/// Normalized terminal text selection span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSelection {
    pub start: GridPoint,
    pub end: GridPoint,
    pub block_mode: bool,
}

impl GridSelection {
    /// Returns endpoints ordered so `ordered_start <= ordered_end`.
    #[must_use]
    pub fn normalized(self) -> (GridPoint, GridPoint) {
        if self.start <= self.end {
            (self.start, self.end)
        } else {
            (self.end, self.start)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_grid_dimensions_and_normalizes_selections() -> Result<()> {
        let dims = GridDimensions::default();
        dims.validate()?;
        assert_eq!(dims.cell_count(), 120 * 36);

        let zero = GridDimensions {
            cols: 0,
            ..dims
        };
        assert!(zero.validate().is_err());

        let sel = GridSelection {
            start: GridPoint { line: 10, col: 4 },
            end: GridPoint { line: 3, col: 12 },
            block_mode: false,
        };
        let (a, b) = sel.normalized();
        assert_eq!(a.line, 3);
        assert_eq!(b.line, 10);
        Ok(())
    }
}
