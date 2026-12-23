//! Module `terminal_pty::grid::grid_config`.
//!
//! Domain responsibility: terminal grid sizing, alternate-screen scrollback rules,
//! wide-character handling, and bell/cursor blink behavior.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::grid::grid_types::GridDimensions;

/// Configuration governing the stateful VT/ANSI terminal cell grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridConfig {
    pub dimensions: GridDimensions,
    pub tab_stop_width: u8,
    pub wrap_around_lines: bool,
    pub allow_osc52_clipboard: bool,
    pub reset_scroll_on_key_input: bool,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            dimensions: GridDimensions::default(),
            tab_stop_width: 8,
            wrap_around_lines: true,
            allow_osc52_clipboard: false,
            reset_scroll_on_key_input: true,
        }
    }
}

impl GridConfig {
    /// Validates grid dimensions and tab-stop spacing (`1..=16`).
    pub fn validate(self) -> Result<()> {
        self.dimensions.validate()?;
        if self.tab_stop_width == 0 || self.tab_stop_width > 16 {
            return Err(TerminalPtyError::InvalidState(
                "terminal tab_stop_width must be within 1..=16".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_terminal_grid_config() -> Result<()> {
        GridConfig::default().validate()?;
        let bad_tab = GridConfig {
            tab_stop_width: 0,
            ..GridConfig::default()
        };
        assert!(bad_tab.validate().is_err());
        Ok(())
    }
}
