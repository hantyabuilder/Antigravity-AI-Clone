//! Module `gpui_shell::input::input_types`.
//!
//! Domain responsibility: drag-threshold state descriptors, wheel scroll scaling
//! modes (pixel vs line deltas), and pointer-capture ownership types.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::input::input_engine::PointerButton;

/// Unit system reported by platform scroll/trackpad wheel events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ScrollUnit {
    /// Precise trackpad delta in logical DIP pixels.
    #[default]
    Pixels,
    /// Discrete mouse wheel notch count scaled by line height.
    Lines,
    /// Page-level scroll increments.
    Pages,
}

/// Active pointer drag operation tracked across mouse-move frames.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointerDragSession {
    pub button: PointerButton,
    pub origin_x: f32,
    pub origin_y: f32,
    pub last_x: f32,
    pub last_y: f32,
    pub threshold_exceeded: bool,
    pub owner_node_id: Option<u64>,
}

impl PointerDragSession {
    /// Updates cursor coordinates and activates `threshold_exceeded` once Euclidean distance >= `threshold_px`.
    pub fn update(&mut self, x: f32, y: f32, threshold_px: f32) -> (f32, f32) {
        let dx = x - self.last_x;
        let dy = y - self.last_y;
        self.last_x = x;
        self.last_y = y;
        if !self.threshold_exceeded {
            let dist_sq = (x - self.origin_x).powi(2) + (y - self.origin_y).powi(2);
            if dist_sq >= threshold_px * threshold_px {
                self.threshold_exceeded = true;
            }
        }
        (dx, dy)
    }
}

/// Tuning constants converting raw wheel units into smooth logical scroll pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScrollSensitivity {
    pub px_per_line: f32,
    pub px_per_page: f32,
    pub momentum_multiplier: f32,
}

impl Default for ScrollSensitivity {
    fn default() -> Self {
        Self {
            px_per_line: 22.0,
            px_per_page: 480.0,
            momentum_multiplier: 1.0,
        }
    }
}

impl ScrollSensitivity {
    /// Validates finite positive scroll conversion constants.
    pub fn validate(&self) -> Result<()> {
        if !self.px_per_line.is_finite()
            || self.px_per_line <= 0.0
            || !self.px_per_page.is_finite()
            || self.px_per_page <= 0.0
            || !self.momentum_multiplier.is_finite()
            || self.momentum_multiplier <= 0.0
        {
            return Err(GpuiShellError::InvalidState(
                "scroll sensitivity multipliers must be finite and positive".to_owned(),
            ));
        }
        Ok(())
    }

    /// Converts `(delta_x, delta_y)` in `unit` into logical DIP scroll pixels.
    #[must_use]
    pub fn to_logical_pixels(&self, delta_x: f32, delta_y: f32, unit: ScrollUnit) -> (f32, f32) {
        let scale = match unit {
            ScrollUnit::Pixels => self.momentum_multiplier,
            ScrollUnit::Lines => self.px_per_line * self.momentum_multiplier,
            ScrollUnit::Pages => self.px_per_page * self.momentum_multiplier,
        };
        (delta_x * scale, delta_y * scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_drag_threshold_and_converts_wheel_units() -> Result<()> {
        let sens = ScrollSensitivity::default();
        sens.validate()?;
        let (dx, dy) = sens.to_logical_pixels(0.0, -3.0, ScrollUnit::Lines);
        assert_eq!(dx, 0.0);
        assert!((dy + 66.0).abs() < 0.01);

        let mut drag = PointerDragSession {
            button: PointerButton::Primary,
            origin_x: 10.0,
            origin_y: 10.0,
            last_x: 10.0,
            last_y: 10.0,
            threshold_exceeded: false,
            owner_node_id: Some(7),
        };
        drag.update(11.0, 11.0, 4.0);
        assert!(!drag.threshold_exceeded);
        drag.update(15.0, 15.0, 4.0);
        assert!(drag.threshold_exceeded);
        Ok(())
    }
}
