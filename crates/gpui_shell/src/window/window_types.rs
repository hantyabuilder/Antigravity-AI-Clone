//! Module `gpui_shell::window::window_types`.
//!
//! Domain responsibility: chrome/titlebar integration preferences, GPU vsync/present
//! modes, and serializable multi-window session snapshots for `gpui_shell`.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::window::window_engine::{LogicalRect, WindowRecord};

/// Window titlebar and client-side decoration preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WindowChromeStyle {
    /// Custom integrated titlebar drawing tabs/branch controls inside the GPU surface.
    #[default]
    IntegratedTitlebar,
    /// Native OS window frame and standard system titlebar.
    NativeSystemFrame,
}

/// Swapchain presentation policy for the `wgpu` surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PresentPolicy {
    /// Vsync FIFO matching monitor refresh (zero tearing, lowest power).
    #[default]
    FifoVsync,
    /// Triple-buffered mailbox reducing input latency when supported.
    MailboxLowLatency,
}

/// Complete serializable snapshot of open IDE windows for restart restoration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowSessionSnapshot {
    pub schema_version: u32,
    pub active_window_id: Option<u64>,
    pub chrome_style: WindowChromeStyle,
    pub present_policy: PresentPolicy,
    pub windows: Vec<WindowRecord>,
}

impl Default for WindowSessionSnapshot {
    fn default() -> Self {
        Self {
            schema_version: 1,
            active_window_id: None,
            chrome_style: WindowChromeStyle::IntegratedTitlebar,
            present_policy: PresentPolicy::FifoVsync,
            windows: Vec::new(),
        }
    }
}

impl WindowSessionSnapshot {
    /// Validates geometry sanity and ensures `active_window_id` references an open window if set.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version == 0 {
            return Err(GpuiShellError::InvalidState(
                "WindowSessionSnapshot schema_version must be >= 1".to_owned(),
            ));
        }
        for win in &self.windows {
            if !win.bounds.is_valid() || !win.restore_bounds.is_valid() {
                return Err(GpuiShellError::InvalidState(format!(
                    "window {} has invalid geometry bounds",
                    win.id
                )));
            }
        }
        if let Some(active_id) = self.active_window_id {
            if !self.windows.iter().any(|w| w.id == active_id) {
                return Err(GpuiShellError::NotFound(format!(
                    "active_window_id {active_id} is not present in snapshot windows"
                )));
            }
        }
        Ok(())
    }
}

/// Centers a dialog or child popup rectangle inside `parent` while clamping to `min_margin`.
#[must_use]
pub fn center_rect_in_parent(
    parent: LogicalRect,
    child_width: f32,
    child_height: f32,
    min_margin: f32,
) -> LogicalRect {
    let w = child_width.min((parent.width - 2.0 * min_margin).max(1.0));
    let h = child_height.min((parent.height - 2.0 * min_margin).max(1.0));
    LogicalRect {
        x: parent.x + (parent.width - w) * 0.5,
        y: parent.y + (parent.height - h) * 0.5,
        width: w,
        height: h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::window_engine::WindowMode;

    #[test]
    fn validates_session_snapshot_and_centers_child_rect() -> Result<()> {
        let bounds = LogicalRect {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let snap = WindowSessionSnapshot {
            schema_version: 1,
            active_window_id: Some(1),
            chrome_style: WindowChromeStyle::IntegratedTitlebar,
            present_policy: PresentPolicy::FifoVsync,
            windows: vec![WindowRecord {
                id: 1,
                title: "Antigravity".to_owned(),
                workspace_root: "/repo".to_owned(),
                bounds,
                restore_bounds: bounds,
                scale_factor: 2.0,
                mode: WindowMode::Normal,
                focused: true,
            }],
        };
        snap.validate()?;

        let modal = center_rect_in_parent(bounds, 440.0, 300.0, 16.0);
        assert_eq!(modal.x, 500.0);
        assert_eq!(modal.y, 300.0);
        Ok(())
    }
}
