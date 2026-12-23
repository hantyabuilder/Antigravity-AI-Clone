//! Module `gpui_shell::window::window_state`.
//!
//! Domain responsibility: single-window runtime bounds, focus/occlusion flags,
//! scale factor updates, and maximized/fullscreen state transitions.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::window::window_config::WindowConfig;
use crate::window::window_engine::{LogicalRect, WindowMode};

/// Mutable runtime state for an individual desktop window in `gpui_shell`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    pub window_id: u64,
    pub title: String,
    pub bounds: LogicalRect,
    pub mode: WindowMode,
    pub scale_factor: f32,
    pub focused: bool,
    pub occluded: bool,
    pub close_requested: bool,
}

impl WindowState {
    /// Creates an initial active window state clamped to `config` minimums.
    pub fn new(
        window_id: u64,
        title: impl Into<String>,
        config: &WindowConfig,
        scale_factor: f32,
    ) -> Result<Self> {
        config.validate()?;
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "window scale_factor must be finite and positive".to_owned(),
            ));
        }

        Ok(Self {
            window_id,
            title: title.into(),
            bounds: LogicalRect {
                x: 0.0,
                y: 0.0,
                width: config.default_width_px.max(config.min_width_px),
                height: config.default_height_px.max(config.min_height_px),
            },
            mode: WindowMode::Windowed,
            scale_factor,
            focused: true,
            occluded: false,
            close_requested: false,
        })
    }

    /// Updates logical window bounds while respecting configured minimum size.
    pub fn apply_resize(&mut self, config: &WindowConfig, width: f32, height: f32) -> Result<()> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "window resize width and height must be finite and positive".to_owned(),
            ));
        }
        self.bounds.width = width.max(config.min_width_px);
        self.bounds.height = height.max(config.min_height_px);
        Ok(())
    }

    /// Returns `true` when GPU frame pacing should render at full refresh rate.
    #[must_use]
    pub const fn should_render_active(&self) -> bool {
        !self.occluded && !self.close_requested
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_clamps_to_minimum_configured_bounds() {
        let cfg = WindowConfig::default();
        let mut st = WindowState::new(1, "Antigravity", &cfg, 2.0).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.apply_resize(&cfg, 120.0, 80.0).is_ok());
            assert!(state.bounds.width >= cfg.min_width_px);
            assert!(state.bounds.height >= cfg.min_height_px);
            assert!(state.should_render_active());
            state.occluded = true;
            assert!(!state.should_render_active());
        }
    }
}
