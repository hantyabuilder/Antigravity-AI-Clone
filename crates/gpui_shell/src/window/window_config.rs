//! Module `gpui_shell::window::window_config`.
//!
//! Domain responsibility: multi-window limits, minimum viewport dimensions,
//! session auto-restore settings, and chrome/titlebar defaults for `gpui_shell`.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::window::window_types::{PresentPolicy, WindowChromeStyle};

/// Startup and resize policy governing OS application windows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowConfig {
    pub default_width_px: f32,
    pub default_height_px: f32,
    pub min_width_px: f32,
    pub min_height_px: f32,
    pub max_open_windows: usize,
    pub chrome_style: WindowChromeStyle,
    pub present_policy: PresentPolicy,
    pub restore_last_session: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            default_width_px: 1440.0,
            default_height_px: 900.0,
            min_width_px: 640.0,
            min_height_px: 420.0,
            max_open_windows: 16,
            chrome_style: WindowChromeStyle::IntegratedTitlebar,
            present_policy: PresentPolicy::FifoVsync,
            restore_last_session: true,
        }
    }
}

impl WindowConfig {
    /// Validates finite window size bounds and ensures defaults exceed minimums.
    pub fn validate(&self) -> Result<()> {
        if !self.min_width_px.is_finite()
            || !self.min_height_px.is_finite()
            || self.min_width_px < 200.0
            || self.min_height_px < 150.0
        {
            return Err(GpuiShellError::InvalidState(
                "window minimum dimensions must be finite and >= 200x150".to_owned(),
            ));
        }
        if !self.default_width_px.is_finite()
            || !self.default_height_px.is_finite()
            || self.default_width_px < self.min_width_px
            || self.default_height_px < self.min_height_px
        {
            return Err(GpuiShellError::InvalidState(
                "default window dimensions must meet or exceed minimum dimensions".to_owned(),
            ));
        }
        if self.max_open_windows == 0 {
            return Err(GpuiShellError::InvalidState(
                "max_open_windows must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }

    /// Clamps requested dimensions `(w, h)` to satisfy configured minimums.
    #[must_use]
    pub fn clamp_dimensions(&self, width: f32, height: f32) -> (f32, f32) {
        let w = if width.is_finite() {
            width.max(self.min_width_px)
        } else {
            self.default_width_px
        };
        let h = if height.is_finite() {
            height.max(self.min_height_px)
        } else {
            self.default_height_px
        };
        (w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_window_config_and_clamps_resizes() -> Result<()> {
        let cfg = WindowConfig::default();
        cfg.validate()?;
        assert_eq!(cfg.clamp_dimensions(300.0, 200.0), (640.0, 420.0));

        let bad = WindowConfig {
            default_width_px: 320.0,
            ..cfg
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
