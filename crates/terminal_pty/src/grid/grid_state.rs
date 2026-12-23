//! Module `terminal_pty::grid::grid_state`.
//!
//! Domain responsibility: terminal viewport cursor coordinates, alternate-screen
//! buffer flag, scrollback offset, and active SGR cell attributes.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::grid::grid_config::GridConfig;
use crate::grid::grid_types::{CellAttributes, GridDimensions, GridPoint};

/// Cursor rendering shape configured via DECSCUSR ANSI escape sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorShapeKind {
    #[default]
    Block,
    Underline,
    Bar,
}

/// Live terminal grid state (cursor, attributes, scrollback offset, alt screen).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridState {
    pub dimensions: GridDimensions,
    pub cursor: GridPoint,
    pub cursor_visible: bool,
    pub cursor_shape: CursorShapeKind,
    pub active_attrs: CellAttributes,
    pub alternate_screen: bool,
    pub scrollback_rows: usize,
    pub viewport_scroll_offset: usize,
}

impl GridState {
    /// Initializes terminal grid state from `config`.
    pub fn from_config(config: &GridConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            dimensions: config.dimensions,
            cursor: GridPoint { row: 0, col: 0 },
            cursor_visible: true,
            cursor_shape: CursorShapeKind::Block,
            active_attrs: CellAttributes::default(),
            alternate_screen: false,
            scrollback_rows: 0,
            viewport_scroll_offset: 0,
        })
    }

    /// Moves cursor safely clamped within current grid dimensions.
    pub fn move_cursor_clamped(&mut self, row: usize, col: usize) {
        let max_row = (self.dimensions.rows as usize).saturating_sub(1);
        let max_col = (self.dimensions.cols as usize).saturating_sub(1);
        self.cursor = GridPoint {
            row: row.min(max_row),
            col: col.min(max_col),
        };
    }

    /// Enters or leaves alternate screen buffer (`\x1b[?1049h` / `\x1b[?1049l`).
    pub fn set_alternate_screen(&mut self, enabled: bool) {
        self.alternate_screen = enabled;
        self.viewport_scroll_offset = 0;
        self.cursor = GridPoint { row: 0, col: 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_cursor_and_resets_scroll_on_alt_screen() {
        let mut st = GridState::from_config(&GridConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.move_cursor_clamped(9999, 9999);
            assert!(state.cursor.row < state.dimensions.rows as usize);
            assert!(state.cursor.col < state.dimensions.cols as usize);
            state.viewport_scroll_offset = 42;
            state.set_alternate_screen(true);
            assert!(state.alternate_screen);
            assert_eq!(state.viewport_scroll_offset, 0);
        }
    }
}
