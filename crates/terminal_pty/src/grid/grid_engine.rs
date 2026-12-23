//! Module `terminal_pty::grid::grid_engine`.
//!
//! Domain responsibility: bounded scrollback terminal cell grid with ANSI
//! style attributes, soft-wrap-aware resize reflow, viewport scrolling, and
//! rectangular text selection extraction.

use crate::error::{Result, TerminalPtyError};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tracing::debug;

/// Bitflag style attributes carried by each terminal cell.
pub const ATTR_BOLD: u8 = 1 << 0;
pub const ATTR_ITALIC: u8 = 1 << 1;
pub const ATTR_UNDERLINE: u8 = 1 << 2;
pub const ATTR_INVERSE: u8 = 1 << 3;

/// Terminal cell color representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellColor {
    Default,
    Ansi(u8),
    Rgb(u8, u8, u8),
}

/// Compact cell record stored inside the terminal grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCell {
    pub ch: char,
    pub fg: CellColor,
    pub bg: CellColor,
    pub attrs: u8,
}

impl Default for GridCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: CellColor::Default,
            bg: CellColor::Default,
            attrs: 0,
        }
    }
}

/// Logical row stored in the grid; `wrapped` marks soft-wrapped continuations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridRow {
    pub cells: Vec<GridCell>,
    pub wrapped: bool,
}

/// Configuration for [`GridEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridConfig {
    pub cols: usize,
    pub rows: usize,
    pub max_scrollback: usize,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            max_scrollback: 2_000,
        }
    }
}

/// Scrollback-aware character grid backing embedded PTY views.
#[derive(Debug, Clone)]
pub struct GridEngine {
    cols: usize,
    rows: usize,
    max_scrollback: usize,
    scrollback: VecDeque<GridRow>,
    screen: Vec<GridRow>,
    cursor_row: usize,
    cursor_col: usize,
    active_fg: CellColor,
    active_bg: CellColor,
    active_attrs: u8,
    viewport_offset: usize,
}

impl GridEngine {
    /// Constructs a blank grid with validated dimensions.
    pub fn new(config: GridConfig) -> Result<Self> {
        if config.cols == 0 || config.rows == 0 {
            return Err(TerminalPtyError::InvalidState(
                "grid cols and rows must be greater than zero".to_owned(),
            ));
        }
        let screen = (0..config.rows).map(|_| blank_row(config.cols)).collect();
        debug!(
            target: "terminal_pty",
            cols = config.cols,
            rows = config.rows,
            max_scrollback = config.max_scrollback,
            "initialized GridEngine"
        );
        Ok(Self {
            cols: config.cols,
            rows: config.rows,
            max_scrollback: config.max_scrollback,
            scrollback: VecDeque::new(),
            screen,
            cursor_row: 0,
            cursor_col: 0,
            active_fg: CellColor::Default,
            active_bg: CellColor::Default,
            active_attrs: 0,
            viewport_offset: 0,
        })
    }

    /// Writes plain UTF-8 text (handling `\n`, `\r`, `\t`, and soft wraps).
    pub fn write_text(&mut self, text: &str) {
        for ch in text.chars() {
            match ch {
                '\r' => self.cursor_col = 0,
                '\n' => self.line_feed(),
                '\t' => {
                    let next_tab = ((self.cursor_col / 8) + 1) * 8;
                    let target = next_tab.min(self.cols.saturating_sub(1));
                    self.cursor_col = target;
                }
                '\x08' => {
                    self.cursor_col = self.cursor_col.saturating_sub(1);
                }
                c if !c.is_control() => self.put_char(c),
                _ => {}
            }
        }
    }

    /// Updates active SGR rendering attributes from a parsed numeric parameter list.
    pub fn apply_sgr(&mut self, params: &[u16]) {
        if params.is_empty() {
            self.reset_style();
            return;
        }
        for &code in params {
            match code {
                0 => self.reset_style(),
                1 => self.active_attrs |= ATTR_BOLD,
                3 => self.active_attrs |= ATTR_ITALIC,
                4 => self.active_attrs |= ATTR_UNDERLINE,
                7 => self.active_attrs |= ATTR_INVERSE,
                22 => self.active_attrs &= !ATTR_BOLD,
                23 => self.active_attrs &= !ATTR_ITALIC,
                24 => self.active_attrs &= !ATTR_UNDERLINE,
                27 => self.active_attrs &= !ATTR_INVERSE,
                30..=37 => self.active_fg = CellColor::Ansi((code - 30) as u8),
                39 => self.active_fg = CellColor::Default,
                40..=47 => self.active_bg = CellColor::Ansi((code - 40) as u8),
                49 => self.active_bg = CellColor::Default,
                90..=97 => self.active_fg = CellColor::Ansi((code - 90 + 8) as u8),
                100..=107 => self.active_bg = CellColor::Ansi((code - 100 + 8) as u8),
                _ => {}
            }
        }
    }

    /// Scrolls the viewport upward by `lines` rows, clamped to scrollback length.
    pub fn scroll_up(&mut self, lines: usize) {
        self.viewport_offset = self
            .viewport_offset
            .saturating_add(lines)
            .min(self.scrollback.len());
    }

    /// Scrolls the viewport downward toward live output.
    pub fn scroll_down(&mut self, lines: usize) {
        self.viewport_offset = self.viewport_offset.saturating_sub(lines);
    }

    /// Resizes the grid and reflows soft-wrapped logical lines cleanly.
    pub fn resize(&mut self, new_cols: usize, new_rows: usize) -> Result<()> {
        if new_cols == 0 || new_rows == 0 {
            return Err(TerminalPtyError::InvalidState(
                "new grid dimensions must be greater than zero".to_owned(),
            ));
        }

        let mut logical_lines: Vec<Vec<GridCell>> = Vec::new();
        let mut current: Vec<GridCell> = Vec::new();
        let all_rows = self.scrollback.iter().chain(self.screen.iter());
        for row in all_rows {
            current.extend_from_slice(&row.cells);
            if !row.wrapped {
                trim_trailing_spaces(&mut current);
                logical_lines.push(std::mem::take(&mut current));
            }
        }
        if !current.is_empty() {
            trim_trailing_spaces(&mut current);
            logical_lines.push(current);
        }

        // Drop empty trailing rows produced by unused screen height.
        while logical_lines.len() > 1 {
            if logical_lines.last().is_some_and(Vec::is_empty) {
                logical_lines.pop();
            } else {
                break;
            }
        }

        let mut reflowed: Vec<GridRow> = Vec::new();
        for line in logical_lines {
            if line.is_empty() {
                reflowed.push(blank_row(new_cols));
                continue;
            }
            let chunk_count = line.len().div_ceil(new_cols);
            for (idx, chunk) in line.chunks(new_cols).enumerate() {
                let mut cells = chunk.to_vec();
                cells.resize(new_cols, GridCell::default());
                reflowed.push(GridRow {
                    cells,
                    wrapped: idx + 1 < chunk_count,
                });
            }
        }

        self.cols = new_cols;
        self.rows = new_rows;
        self.scrollback.clear();
        self.screen.clear();

        if reflowed.len() > new_rows {
            let split_at = reflowed.len() - new_rows;
            let keep_scroll = split_at.min(self.max_scrollback);
            let start_scroll = split_at - keep_scroll;
            for row in reflowed.drain(start_scroll..split_at) {
                self.scrollback.push_back(row);
            }
            // Drop any remaining older rows before start_scroll.
            reflowed.drain(0..start_scroll);
        }
        self.screen = reflowed;
        while self.screen.len() < new_rows {
            self.screen.push(blank_row(new_cols));
        }

        self.cursor_row = self.cursor_row.min(new_rows.saturating_sub(1));
        self.cursor_col = self.cursor_col.min(new_cols.saturating_sub(1));
        self.viewport_offset = self.viewport_offset.min(self.scrollback.len());
        Ok(())
    }

    /// Returns a rectangular plain-text extract from visible screen coordinates.
    #[must_use]
    pub fn extract_rect(
        &self,
        start_row: usize,
        start_col: usize,
        end_row: usize,
        end_col: usize,
    ) -> String {
        let r0 = start_row.min(end_row).min(self.rows.saturating_sub(1));
        let r1 = start_row.max(end_row).min(self.rows.saturating_sub(1));
        let c0 = start_col.min(end_col).min(self.cols.saturating_sub(1));
        let c1 = start_col.max(end_col).min(self.cols.saturating_sub(1));

        let mut lines = Vec::new();
        for r in r0..=r1 {
            if let Some(row) = self.screen.get(r) {
                let text: String = row.cells[c0..=c1].iter().map(|c| c.ch).collect();
                lines.push(text.trim_end().to_owned());
            }
        }
        lines.join("\n")
    }

    /// Current grid dimensions `(cols, rows)`.
    #[must_use]
    pub fn dimensions(&self) -> (usize, usize) {
        (self.cols, self.rows)
    }

    /// Current cursor position `(row, col)`.
    #[must_use]
    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col)
    }

    /// Number of lines currently stored in scrollback.
    #[must_use]
    pub fn scrollback_len(&self) -> usize {
        self.scrollback.len()
    }

    /// Returns a visible screen row reference.
    #[must_use]
    pub fn screen_row(&self, row: usize) -> Option<&GridRow> {
        self.screen.get(row)
    }

    fn reset_style(&mut self) {
        self.active_fg = CellColor::Default;
        self.active_bg = CellColor::Default;
        self.active_attrs = 0;
    }

    fn put_char(&mut self, ch: char) {
        if self.cursor_col >= self.cols {
            if let Some(row) = self.screen.get_mut(self.cursor_row) {
                row.wrapped = true;
            }
            self.line_feed();
            self.cursor_col = 0;
        }
        if let Some(row) = self.screen.get_mut(self.cursor_row) {
            if let Some(cell) = row.cells.get_mut(self.cursor_col) {
                *cell = GridCell {
                    ch,
                    fg: self.active_fg,
                    bg: self.active_bg,
                    attrs: self.active_attrs,
                };
            }
        }
        self.cursor_col = self.cursor_col.saturating_add(1);
    }

    fn line_feed(&mut self) {
        self.cursor_col = 0;
        if self.cursor_row + 1 < self.rows {
            self.cursor_row += 1;
            return;
        }
        let top = self.screen.remove(0);
        if self.max_scrollback > 0 {
            if self.scrollback.len() >= self.max_scrollback {
                self.scrollback.pop_front();
            }
            self.scrollback.push_back(top);
        }
        self.screen.push(blank_row(self.cols));
        self.viewport_offset = self.viewport_offset.min(self.scrollback.len());
    }
}

fn blank_row(cols: usize) -> GridRow {
    GridRow {
        cells: vec![GridCell::default(); cols],
        wrapped: false,
    }
}

fn trim_trailing_spaces(cells: &mut Vec<GridCell>) {
    while let Some(last) = cells.last() {
        if last.ch == ' ' && last.bg == CellColor::Default && last.attrs == 0 {
            cells.pop();
        } else {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_scrollback_preserve_history() -> Result<()> {
        let mut grid = GridEngine::new(GridConfig {
            cols: 10,
            rows: 3,
            max_scrollback: 5,
        })?;
        grid.write_text("line1\nline2\nline3\nline4");
        assert_eq!(grid.scrollback_len(), 1);
        assert_eq!(grid.extract_rect(0, 0, 2, 9), "line2\nline3\nline4");
        Ok(())
    }

    #[test]
    fn resize_reflows_soft_wrapped_lines() -> Result<()> {
        let mut grid = GridEngine::new(GridConfig {
            cols: 5,
            rows: 4,
            max_scrollback: 10,
        })?;
        grid.write_text("abcdefghij");
        grid.resize(10, 4)?;
        assert_eq!(grid.extract_rect(0, 0, 0, 9), "abcdefghij");
        Ok(())
    }

    #[test]
    fn sgr_attributes_attach_to_cells() -> Result<()> {
        let mut grid = GridEngine::new(GridConfig::default())?;
        grid.apply_sgr(&[1, 31]);
        grid.write_text("X");
        let cell = grid.screen_row(0).map(|r| r.cells[0]);
        assert_eq!(cell.map(|c| c.fg), Some(CellColor::Ansi(1)));
        assert_eq!(cell.map(|c| c.attrs & ATTR_BOLD), Some(ATTR_BOLD));
        Ok(())
    }
}
