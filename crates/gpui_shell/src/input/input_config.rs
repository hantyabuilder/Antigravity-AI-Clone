//! Module `gpui_shell::input::input_config`.
//!
//! Domain responsibility: drag hysteresis thresholds, multi-click timing
//! windows, key-repeat delays, and wheel sensitivity presets for `gpui_shell`.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::input::input_types::ScrollSensitivity;

/// User-configurable pointer, keyboard repeat, and scroll sensitivity preferences.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InputConfig {
    pub drag_threshold_px: f32,
    pub double_click_ms: u64,
    pub key_repeat_delay_ms: u64,
    pub key_repeat_interval_ms: u64,
    pub scroll: ScrollSensitivity,
    pub natural_scrolling: bool,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            drag_threshold_px: 4.0,
            double_click_ms: 400,
            key_repeat_delay_ms: 350,
            key_repeat_interval_ms: 30,
            scroll: ScrollSensitivity::default(),
            natural_scrolling: false,
        }
    }
}

impl InputConfig {
    /// Validates pointer thresholds, click/repeat timings, and nested scroll sensitivity.
    pub fn validate(&self) -> Result<()> {
        if !self.drag_threshold_px.is_finite() || self.drag_threshold_px < 0.0 {
            return Err(GpuiShellError::InvalidState(
                "drag_threshold_px must be finite and >= 0".to_owned(),
            ));
        }
        if self.double_click_ms < 100
            || self.key_repeat_delay_ms == 0
            || self.key_repeat_interval_ms == 0
        {
            return Err(GpuiShellError::InvalidState(
                "input double-click and key-repeat timings must be positive (>=100ms click)"
                    .to_owned(),
            ));
        }
        self.scroll.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_input_config_timings_and_scroll() -> Result<()> {
        InputConfig::default().validate()?;

        let bad_click = InputConfig {
            double_click_ms: 20,
            ..InputConfig::default()
        };
        assert!(bad_click.validate().is_err());

        let bad_drag = InputConfig {
            drag_threshold_px: -1.0,
            ..InputConfig::default()
        };
        assert!(bad_drag.validate().is_err());
        Ok(())
    }
}
