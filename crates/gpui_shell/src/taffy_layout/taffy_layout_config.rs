//! Module `gpui_shell::taffy_layout::taffy_layout_config`.
//!
//! Domain responsibility: tree depth limits, HiDPI pixel-grid rounding rules,
//! incremental layout caching, and resize debounce budgets for Taffy layout passes.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Pixel snapping mode preventing blurry 1px borders on fractional DPI displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PixelRoundingMode {
    #[default]
    RoundToPhysicalPixel,
    SubpixelUnrounded,
}

/// Global layout-engine settings governing Taffy Flexbox/Grid passes in `gpui_shell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutConfig {
    pub rounding: PixelRoundingMode,
    pub max_tree_depth: usize,
    pub max_nodes_per_frame: usize,
    pub cache_intrinsic_sizes: bool,
    pub layout_budget_us: u64,
}

impl Default for TaffyLayoutConfig {
    fn default() -> Self {
        Self {
            rounding: PixelRoundingMode::RoundToPhysicalPixel,
            max_tree_depth: 128,
            max_nodes_per_frame: 32_768,
            cache_intrinsic_sizes: true,
            layout_budget_us: 2_500,
        }
    }
}

impl TaffyLayoutConfig {
    /// Validates non-zero layout depth, node capacity, and timing budgets.
    pub fn validate(&self) -> Result<()> {
        if self.max_tree_depth == 0 || self.max_nodes_per_frame == 0 || self.layout_budget_us == 0 {
            return Err(GpuiShellError::InvalidState(
                "taffy layout depth, max_nodes_per_frame, and layout_budget_us must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Snaps a logical coordinate to the nearest physical pixel grid when rounding is enabled.
    #[must_use]
    pub fn snap_logical_coord(&self, logical_px: f32, scale_factor: f32) -> f32 {
        if !logical_px.is_finite() || !scale_factor.is_finite() || scale_factor <= 0.0 {
            return 0.0;
        }
        match self.rounding {
            PixelRoundingMode::RoundToPhysicalPixel => {
                (logical_px * scale_factor).round() / scale_factor
            }
            PixelRoundingMode::SubpixelUnrounded => logical_px,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_layout_config_and_snaps_hidpi_coords() -> Result<()> {
        let cfg = TaffyLayoutConfig::default();
        cfg.validate()?;
        let snapped = cfg.snap_logical_coord(10.3, 2.0);
        assert!((snapped - 10.5).abs() < f32::EPSILON);

        let zero_budget = TaffyLayoutConfig {
            layout_budget_us: 0,
            ..cfg
        };
        assert!(zero_budget.validate().is_err());
        Ok(())
    }
}
