//! Module `terminal_pty::rendering::rendering_engine`.
//!
//! Domain responsibility: transforms terminal cell grids into draw-call-minimal
//! GPU background quad runs, glyph draw instances, cursor geometry, and
//! dirty-row invalidation tracking.

use crate::error::{Result, TerminalPtyError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tracing::debug;

/// RGBA color encoded for shader consumption.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// Renderable snapshot cell passed into [`RenderingEngine::build_frame`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderCell {
    pub ch: char,
    pub fg: Rgba8,
    pub bg: Rgba8,
    pub bold: bool,
    pub underline: bool,
}

/// Cursor rendering shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorShape {
    Block,
    Beam,
    Underline,
}

/// Coalesced background fill rectangle spanning adjacent identically colored cells.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BgQuadRun {
    pub row: usize,
    pub start_col: usize,
    pub col_span: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: Rgba8,
}

/// Single positioned glyph instance emitted for atlas rendering.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GlyphInstance {
    pub ch: char,
    pub x: f32,
    pub y: f32,
    pub fg: Rgba8,
    pub bold: bool,
}

/// Underline decoration line spanning adjacent underlined cells.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DecorationSpan {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub color: Rgba8,
}

/// Cursor quad geometry emitted with each frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CursorQuad {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub shape: CursorShape,
}

/// Complete batched terminal render frame ready for `wgpu` upload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerminalRenderFrame {
    pub bg_runs: Vec<BgQuadRun>,
    pub glyphs: Vec<GlyphInstance>,
    pub underlines: Vec<DecorationSpan>,
    pub cursor: Option<CursorQuad>,
    pub rendered_rows: usize,
}

/// Cell metric configuration for [`RenderingEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RenderMetrics {
    pub cell_width: f32,
    pub cell_height: f32,
    pub default_bg: Rgba8,
    pub cursor_shape: CursorShape,
}

impl Default for RenderMetrics {
    fn default() -> Self {
        Self {
            cell_width: 8.5,
            cell_height: 18.0,
            default_bg: Rgba8 {
                r: 18,
                g: 20,
                b: 26,
                a: 255,
            },
            cursor_shape: CursorShape::Block,
        }
    }
}

/// Builds coalesced terminal draw batches and tracks dirty rows across frames.
#[derive(Debug, Clone)]
pub struct RenderingEngine {
    metrics: RenderMetrics,
    dirty_rows: BTreeSet<usize>,
    full_redraw: bool,
}

impl RenderingEngine {
    /// Creates a new terminal rendering batcher with validated cell metrics.
    pub fn new(metrics: RenderMetrics) -> Result<Self> {
        if !metrics.cell_width.is_finite()
            || !metrics.cell_height.is_finite()
            || metrics.cell_width <= 0.0
            || metrics.cell_height <= 0.0
        {
            return Err(TerminalPtyError::InvalidState(
                "cell metrics must be finite positive numbers".to_owned(),
            ));
        }
        debug!(
            target: "terminal_pty",
            cell_w = metrics.cell_width,
            cell_h = metrics.cell_height,
            "initialized RenderingEngine"
        );
        Ok(Self {
            metrics,
            dirty_rows: BTreeSet::new(),
            full_redraw: true,
        })
    }

    /// Marks a specific screen row dirty for the next frame build.
    pub fn mark_row_dirty(&mut self, row: usize) {
        self.dirty_rows.insert(row);
    }

    /// Requests a full redraw on the next frame (e.g., after resize or theme change).
    pub fn invalidate_all(&mut self) {
        self.full_redraw = true;
    }

    /// Converts visible grid rows into coalesced background runs, glyph instances,
    /// underline spans, and cursor geometry.
    pub fn build_frame(
        &mut self,
        rows: &[Vec<RenderCell>],
        cursor_pos: Option<(usize, usize)>,
    ) -> TerminalRenderFrame {
        let mut bg_runs = Vec::new();
        let mut glyphs = Vec::new();
        let mut underlines = Vec::new();
        let mut rendered_rows = 0usize;

        let cw = self.metrics.cell_width;
        let ch = self.metrics.cell_height;

        for (row_idx, cells) in rows.iter().enumerate() {
            if !self.full_redraw && !self.dirty_rows.contains(&row_idx) {
                continue;
            }
            rendered_rows = rendered_rows.saturating_add(1);
            let y = (row_idx as f32) * ch;

            // Coalesce adjacent non-default background colors into a single quad.
            let mut col = 0usize;
            while col < cells.len() {
                let bg = cells[col].bg;
                if bg == self.metrics.default_bg {
                    col += 1;
                    continue;
                }
                let start = col;
                while col < cells.len() && cells[col].bg == bg {
                    col += 1;
                }
                let span = col - start;
                bg_runs.push(BgQuadRun {
                    row: row_idx,
                    start_col: start,
                    col_span: span,
                    x: (start as f32) * cw,
                    y,
                    width: (span as f32) * cw,
                    height: ch,
                    color: bg,
                });
            }

            // Coalesce underline decoration spans and collect visible glyphs.
            let mut u_col = 0usize;
            while u_col < cells.len() {
                if !cells[u_col].underline {
                    u_col += 1;
                    continue;
                }
                let fg = cells[u_col].fg;
                let start = u_col;
                while u_col < cells.len() && cells[u_col].underline && cells[u_col].fg == fg {
                    u_col += 1;
                }
                underlines.push(DecorationSpan {
                    x: (start as f32) * cw,
                    y: y + ch - 2.0,
                    width: ((u_col - start) as f32) * cw,
                    color: fg,
                });
            }

            for (col_idx, cell) in cells.iter().enumerate() {
                if cell.ch != ' ' && cell.ch != '\0' {
                    glyphs.push(GlyphInstance {
                        ch: cell.ch,
                        x: (col_idx as f32) * cw,
                        y,
                        fg: cell.fg,
                        bold: cell.bold,
                    });
                }
            }
        }

        let cursor = cursor_pos.map(|(r, c)| {
            let x = (c as f32) * cw;
            let y = (r as f32) * ch;
            match self.metrics.cursor_shape {
                CursorShape::Block => CursorQuad {
                    x,
                    y,
                    width: cw,
                    height: ch,
                    shape: CursorShape::Block,
                },
                CursorShape::Beam => CursorQuad {
                    x,
                    y,
                    width: 2.0,
                    height: ch,
                    shape: CursorShape::Beam,
                },
                CursorShape::Underline => CursorQuad {
                    x,
                    y: y + ch - 2.0,
                    width: cw,
                    height: 2.0,
                    shape: CursorShape::Underline,
                },
            }
        });

        self.dirty_rows.clear();
        self.full_redraw = false;

        TerminalRenderFrame {
            bg_runs,
            glyphs,
            underlines,
            cursor,
            rendered_rows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_adjacent_bg_runs_and_tracks_dirty_rows() -> Result<()> {
        let metrics = RenderMetrics::default();
        let red = Rgba8 { r: 200, g: 30, b: 30, a: 255 };
        let fg = Rgba8 { r: 240, g: 240, b: 240, a: 255 };
        let row0 = vec![
            RenderCell { ch: 'H', fg, bg: red, bold: true, underline: true },
            RenderCell { ch: 'i', fg, bg: red, bold: false, underline: true },
            RenderCell { ch: ' ', fg, bg: metrics.default_bg, bold: false, underline: false },
        ];
        let row1 = vec![
            RenderCell { ch: '>', fg, bg: metrics.default_bg, bold: false, underline: false },
        ];
        let mut engine = RenderingEngine::new(metrics)?;
        let f1 = engine.build_frame(&[row0.clone(), row1.clone()], Some((1, 1)));
        assert_eq!(f1.bg_runs.len(), 1);
        assert_eq!(f1.bg_runs[0].col_span, 2);
        assert_eq!(f1.underlines.len(), 1);
        assert_eq!(f1.glyphs.len(), 3);
        assert_eq!(f1.rendered_rows, 2);

        // Without dirty rows, next frame skips row work.
        let f2 = engine.build_frame(&[row0.clone(), row1.clone()], Some((1, 1)));
        assert_eq!(f2.rendered_rows, 0);

        engine.mark_row_dirty(1);
        let f3 = engine.build_frame(&[row0, row1], Some((1, 1)));
        assert_eq!(f3.rendered_rows, 1);
        Ok(())
    }
}
