//! Module `editor_core::layout_map::row_height`.
//!
//! Domain responsibility: variable display-row height indexing for code viewports
//! containing inline diff widgets, diagnostic banners, and sticky headers, with
//! fast pixel-to-row and row-to-pixel translation.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Vertical pixel metric policy for code viewport display lines.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RowHeightSpec {
    pub base_line_height_px: f32,
    pub block_padding_px: f32,
    pub min_line_height_px: f32,
}

impl Default for RowHeightSpec {
    fn default() -> Self {
        Self {
            base_line_height_px: 20.0,
            block_padding_px: 4.0,
            min_line_height_px: 12.0,
        }
    }
}

impl RowHeightSpec {
    /// Validates finite positive row heights.
    pub fn validate(self) -> Result<()> {
        if !self.base_line_height_px.is_finite()
            || !self.min_line_height_px.is_finite()
            || !self.block_padding_px.is_finite()
        {
            return Err(EditorCoreError::InvalidState(
                "row height metrics must be finite".to_owned(),
            ));
        }
        if self.base_line_height_px < self.min_line_height_px || self.min_line_height_px <= 0.0 {
            return Err(EditorCoreError::InvalidState(
                "base_line_height_px must be >= min_line_height_px > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Optional vertical height override attached to a specific display row (e.g. inline diff card).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RowHeightOverride {
    pub display_row: usize,
    pub height_px: f32,
}

/// Computes cumulative Y pixel offsets and performs binary-free linear/sparse lookup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariableRowLayout {
    spec: RowHeightSpec,
    total_rows: usize,
    overrides: Vec<RowHeightOverride>,
}

impl VariableRowLayout {
    /// Constructs a layout ledger with normalized ascending overrides.
    pub fn new(
        spec: RowHeightSpec,
        total_rows: usize,
        mut overrides: Vec<RowHeightOverride>,
    ) -> Result<Self> {
        spec.validate()?;
        overrides.retain(|o| o.display_row < total_rows && o.height_px.is_finite() && o.height_px >= spec.min_line_height_px);
        overrides.sort_by_key(|o| o.display_row);
        overrides.dedup_by_key(|o| o.display_row);
        Ok(Self {
            spec,
            total_rows,
            overrides,
        })
    }

    /// Returns the vertical Y start coordinate in pixels for `display_row`.
    #[must_use]
    pub fn y_offset_for_row(&self, display_row: usize) -> f32 {
        let clamped_row = display_row.min(self.total_rows);
        let mut y = (clamped_row as f32) * self.spec.base_line_height_px;
        for ov in &self.overrides {
            if ov.display_row < clamped_row {
                y += ov.height_px - self.spec.base_line_height_px;
            }
        }
        y
    }

    /// Total scrollable pixel height across all display rows.
    #[must_use]
    pub fn total_height_px(&self) -> f32 {
        self.y_offset_for_row(self.total_rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_row_layout_accounts_for_inline_widget_overrides() {
        let layout = VariableRowLayout::new(
            RowHeightSpec::default(),
            10,
            vec![RowHeightOverride {
                display_row: 3,
                height_px: 64.0,
            }],
        );
        assert!(layout.is_ok());
        if let Ok(layout) = layout {
            assert!((layout.y_offset_for_row(3) - 60.0).abs() < 0.01);
            assert!((layout.y_offset_for_row(4) - 124.0).abs() < 0.01);
            assert!((layout.total_height_px() - 244.0).abs() < 0.01);
        }
    }
}
