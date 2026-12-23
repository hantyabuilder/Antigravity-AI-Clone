//! Module `gpui_shell::window::window_engine`.
//!
//! Domain responsibility: multi-window state management with HiDPI coordinate
//! conversion, display-bounds clamping, maximize/fullscreen restore geometry,
//! MRU focus tracking, and session serialization.

use crate::error::{GpuiShellError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Logical (DIP) rectangle describing a window or display work area.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LogicalRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl LogicalRect {
    /// Returns true if width and height are finite and strictly positive.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    /// Converts this logical rectangle into physical pixels for a HiDPI scale.
    #[must_use]
    pub fn to_physical(&self, scale_factor: f32) -> PhysicalRect {
        let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        PhysicalRect {
            x: (self.x * scale).round() as i32,
            y: (self.y * scale).round() as i32,
            width: (self.width * scale).round().max(1.0) as u32,
            height: (self.height * scale).round().max(1.0) as u32,
        }
    }
}

/// Physical pixel rectangle sent to the OS windowing surface and `wgpu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicalRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Display monitor descriptor used for clamping restored window bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayBounds {
    pub display_id: String,
    pub work_area: LogicalRect,
    pub scale_factor: f32,
}

/// Presentation mode of a desktop window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowMode {
    Normal,
    Minimized,
    Maximized,
    Fullscreen,
}

/// Persisted state for a single IDE window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowRecord {
    pub id: u64,
    pub title: String,
    pub workspace_root: String,
    pub bounds: LogicalRect,
    pub restore_bounds: LogicalRect,
    pub scale_factor: f32,
    pub mode: WindowMode,
    pub focused: bool,
}

/// Configuration constraints for [`WindowEngine`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowEngineConfig {
    pub min_width: f32,
    pub min_height: f32,
    pub default_width: f32,
    pub default_height: f32,
    pub max_windows: usize,
}

impl Default for WindowEngineConfig {
    fn default() -> Self {
        Self {
            min_width: 640.0,
            min_height: 420.0,
            default_width: 1280.0,
            default_height: 820.0,
            max_windows: 32,
        }
    }
}

/// Snapshot emitted when saving desktop shell window layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowSessionSnapshot {
    pub windows: Vec<WindowRecord>,
    pub focus_order: Vec<u64>,
}

/// Pure-Rust multi-window lifecycle and geometry manager.
#[derive(Debug, Clone)]
pub struct WindowEngine {
    config: WindowEngineConfig,
    displays: Vec<DisplayBounds>,
    windows: BTreeMap<u64, WindowRecord>,
    focus_order: Vec<u64>,
    next_id: u64,
}

impl WindowEngine {
    /// Constructs a new window manager with validated geometry limits.
    pub fn new(config: WindowEngineConfig, displays: Vec<DisplayBounds>) -> Result<Self> {
        if config.max_windows == 0 {
            return Err(GpuiShellError::InvalidState(
                "max_windows must be greater than zero".to_owned(),
            ));
        }
        if !config.min_width.is_finite()
            || !config.min_height.is_finite()
            || config.min_width <= 0.0
            || config.min_height <= 0.0
        {
            return Err(GpuiShellError::InvalidState(
                "minimum window dimensions must be positive finite values".to_owned(),
            ));
        }
        if config.default_width < config.min_width || config.default_height < config.min_height {
            return Err(GpuiShellError::InvalidState(
                "default window dimensions must be >= minimum dimensions".to_owned(),
            ));
        }
        for display in &displays {
            if !display.work_area.is_valid() {
                return Err(GpuiShellError::InvalidState(format!(
                    "display '{}' has invalid work area",
                    display.display_id
                )));
            }
            if !display.scale_factor.is_finite() || display.scale_factor <= 0.0 {
                return Err(GpuiShellError::InvalidState(format!(
                    "display '{}' has invalid scale factor",
                    display.display_id
                )));
            }
        }
        debug!(
            target: "gpui_shell",
            display_count = displays.len(),
            "initialized WindowEngine"
        );
        Ok(Self {
            config,
            displays,
            windows: BTreeMap::new(),
            focus_order: Vec::new(),
            next_id: 1,
        })
    }

    /// Creates and focuses a new window, clamping requested bounds to known displays.
    pub fn open_window(
        &mut self,
        title: impl Into<String>,
        workspace_root: impl Into<String>,
        requested: Option<LogicalRect>,
    ) -> Result<WindowRecord> {
        if self.windows.len() >= self.config.max_windows {
            return Err(GpuiShellError::InvalidState(format!(
                "window limit reached ({})",
                self.config.max_windows
            )));
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);

        let fallback = LogicalRect {
            x: 80.0 + ((id % 8) as f32) * 24.0,
            y: 60.0 + ((id % 8) as f32) * 24.0,
            width: self.config.default_width,
            height: self.config.default_height,
        };
        let raw_bounds = match requested {
            Some(rect) if rect.is_valid() => rect,
            _ => fallback,
        };
        let (bounds, scale_factor) = self.clamp_to_displays(raw_bounds);

        let record = WindowRecord {
            id,
            title: title.into(),
            workspace_root: workspace_root.into(),
            bounds,
            restore_bounds: bounds,
            scale_factor,
            mode: WindowMode::Normal,
            focused: false,
        };
        self.windows.insert(id, record);
        self.focus_window(id)?;
        self.windows
            .get(&id)
            .cloned()
            .ok_or_else(|| GpuiShellError::NotFound(format!("window {id}")))
    }

    /// Closes a window and transfers focus to the next most-recently-used window.
    pub fn close_window(&mut self, id: u64) -> Result<WindowRecord> {
        let removed = self
            .windows
            .remove(&id)
            .ok_or_else(|| GpuiShellError::NotFound(format!("window {id}")))?;
        self.focus_order.retain(|wid| *wid != id);
        if let Some(&next_focus) = self.focus_order.last() {
            if let Some(win) = self.windows.get_mut(&next_focus) {
                win.focused = true;
            }
        }
        Ok(removed)
    }

    /// Marks the given window focused and updates the MRU focus stack.
    pub fn focus_window(&mut self, id: u64) -> Result<()> {
        if !self.windows.contains_key(&id) {
            return Err(GpuiShellError::NotFound(format!("window {id}")));
        }
        for win in self.windows.values_mut() {
            win.focused = win.id == id;
        }
        self.focus_order.retain(|wid| *wid != id);
        self.focus_order.push(id);
        Ok(())
    }

    /// Updates a window's logical bounds (clamped) when in normal mode.
    pub fn set_bounds(&mut self, id: u64, bounds: LogicalRect) -> Result<LogicalRect> {
        if !bounds.is_valid() {
            return Err(GpuiShellError::InvalidState(
                "window bounds must be finite and positive".to_owned(),
            ));
        }
        let (clamped, scale) = self.clamp_to_displays(bounds);
        let win = self
            .windows
            .get_mut(&id)
            .ok_or_else(|| GpuiShellError::NotFound(format!("window {id}")))?;
        win.bounds = clamped;
        win.scale_factor = scale;
        if win.mode == WindowMode::Normal {
            win.restore_bounds = clamped;
        }
        Ok(clamped)
    }

    /// Transitions window presentation mode, preserving/restoring normal geometry.
    pub fn set_mode(&mut self, id: u64, mode: WindowMode) -> Result<WindowRecord> {
        let display_area = self
            .windows
            .get(&id)
            .map(|w| self.best_display_for(w.bounds).map(|d| d.work_area))
            .ok_or_else(|| GpuiShellError::NotFound(format!("window {id}")))?;

        let win = self
            .windows
            .get_mut(&id)
            .ok_or_else(|| GpuiShellError::NotFound(format!("window {id}")))?;

        if win.mode == WindowMode::Normal && mode != WindowMode::Normal {
            win.restore_bounds = win.bounds;
        }
        win.mode = mode;
        match mode {
            WindowMode::Normal => win.bounds = win.restore_bounds,
            WindowMode::Maximized | WindowMode::Fullscreen => {
                if let Some(area) = display_area {
                    win.bounds = area;
                }
            }
            WindowMode::Minimized => {}
        }
        Ok(win.clone())
    }

    /// Returns the currently focused window if one exists.
    #[must_use]
    pub fn focused_window(&self) -> Option<&WindowRecord> {
        let id = *self.focus_order.last()?;
        self.windows.get(&id)
    }

    /// Captures a serializable snapshot for session restoration.
    #[must_use]
    pub fn snapshot(&self) -> WindowSessionSnapshot {
        WindowSessionSnapshot {
            windows: self.windows.values().cloned().collect(),
            focus_order: self.focus_order.clone(),
        }
    }

    /// Serializes the current session snapshot to JSON.
    pub fn snapshot_json(&self) -> Result<String> {
        Ok(serde_json::to_string(&self.snapshot())?)
    }

    /// Restores windows from a snapshot, clamping bounds against active displays.
    pub fn restore_snapshot(&mut self, snapshot: &WindowSessionSnapshot) -> Result<usize> {
        self.windows.clear();
        self.focus_order.clear();
        let mut max_id = 0u64;
        for win in snapshot.windows.iter().take(self.config.max_windows) {
            let (clamped, scale) = self.clamp_to_displays(win.restore_bounds);
            let mut copy = win.clone();
            copy.restore_bounds = clamped;
            copy.scale_factor = scale;
            if copy.mode == WindowMode::Normal {
                copy.bounds = clamped;
            }
            copy.focused = false;
            max_id = max_id.max(copy.id);
            self.windows.insert(copy.id, copy);
        }
        for &wid in &snapshot.focus_order {
            if self.windows.contains_key(&wid) && !self.focus_order.contains(&wid) {
                self.focus_order.push(wid);
            }
        }
        if let Some(&last) = self.focus_order.last() {
            if let Some(win) = self.windows.get_mut(&last) {
                win.focused = true;
            }
        }
        self.next_id = max_id.saturating_add(1).max(1);
        Ok(self.windows.len())
    }

    fn best_display_for(&self, rect: LogicalRect) -> Option<&DisplayBounds> {
        let cx = rect.x + rect.width * 0.5;
        let cy = rect.y + rect.height * 0.5;
        self.displays
            .iter()
            .find(|d| {
                cx >= d.work_area.x
                    && cx <= d.work_area.x + d.work_area.width
                    && cy >= d.work_area.y
                    && cy <= d.work_area.y + d.work_area.height
            })
            .or_else(|| self.displays.first())
    }

    fn clamp_to_displays(&self, rect: LogicalRect) -> (LogicalRect, f32) {
        let width = rect.width.max(self.config.min_width);
        let height = rect.height.max(self.config.min_height);
        let Some(display) = self.best_display_for(rect) else {
            return (
                LogicalRect {
                    x: rect.x,
                    y: rect.y,
                    width,
                    height,
                },
                1.0,
            );
        };
        let area = display.work_area;
        let cw = width.min(area.width);
        let ch = height.min(area.height);
        let max_x = area.x + (area.width - cw).max(0.0);
        let max_y = area.y + (area.height - ch).max(0.0);
        let cx = rect.x.clamp(area.x, max_x);
        let cy = rect.y.clamp(area.y, max_y);
        (
            LogicalRect {
                x: cx,
                y: cy,
                width: cw,
                height: ch,
            },
            display.scale_factor,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn primary_display() -> DisplayBounds {
        DisplayBounds {
            display_id: "main".to_owned(),
            work_area: LogicalRect {
                x: 0.0,
                y: 0.0,
                width: 1920.0,
                height: 1080.0,
            },
            scale_factor: 2.0,
        }
    }

    #[test]
    fn clamps_offscreen_window_and_converts_hidpi() -> Result<()> {
        let mut engine = WindowEngine::new(WindowEngineConfig::default(), vec![primary_display()])?;
        let win = engine.open_window(
            "Antigravity",
            "/workspace",
            Some(LogicalRect {
                x: 9000.0,
                y: -200.0,
                width: 1200.0,
                height: 700.0,
            }),
        )?;
        assert_eq!(win.bounds.x, 720.0);
        assert_eq!(win.bounds.y, 0.0);
        let phys = win.bounds.to_physical(win.scale_factor);
        assert_eq!(phys.width, 2400);
        assert_eq!(phys.height, 1400);
        Ok(())
    }

    #[test]
    fn maximize_and_restore_preserve_normal_bounds() -> Result<()> {
        let mut engine = WindowEngine::new(WindowEngineConfig::default(), vec![primary_display()])?;
        let win = engine.open_window("Editor", "/repo", None)?;
        let original = win.bounds;

        let max_win = engine.set_mode(win.id, WindowMode::Maximized)?;
        assert_eq!(max_win.bounds.width, 1920.0);
        assert_eq!(max_win.bounds.height, 1080.0);

        let restored = engine.set_mode(win.id, WindowMode::Normal)?;
        assert_eq!(restored.bounds, original);
        Ok(())
    }

    #[test]
    fn closing_focused_window_transfers_focus_mru() -> Result<()> {
        let mut engine = WindowEngine::new(WindowEngineConfig::default(), vec![primary_display()])?;
        let w1 = engine.open_window("One", "/a", None)?;
        let w2 = engine.open_window("Two", "/b", None)?;
        assert_eq!(engine.focused_window().map(|w| w.id), Some(w2.id));

        engine.close_window(w2.id)?;
        assert_eq!(engine.focused_window().map(|w| w.id), Some(w1.id));
        Ok(())
    }
}
