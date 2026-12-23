//! Named terminal pane multiplexer tracking splits, focus routing, and exit lifecycles.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, TerminalPtyError};

/// Stable identifier assigned to a multiplexed PTY pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PaneId(pub u64);

/// Axis used when dividing the active viewport between terminal panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}

/// Runtime lifecycle of a pane's backing shell process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaneStatus {
    Running,
    Exited { code: i32 },
}

/// Metadata tracked for each live or exited terminal pane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalPane {
    pub id: PaneId,
    pub title: String,
    pub cwd: String,
    pub split_axis: SplitAxis,
    pub status: PaneStatus,
}

/// Normalized `[0.0, 1.0]` layout rectangle emitted for GPU terminal rendering.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaneRect {
    pub pane_id: PaneId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Coordinates multiple named PTY panes with deterministic focus and layout splitting.
#[derive(Debug, Clone, Default)]
pub struct MultiplexerEngine {
    panes: BTreeMap<PaneId, TerminalPane>,
    order: Vec<PaneId>,
    focused: Option<PaneId>,
    next_id: u64,
}

impl MultiplexerEngine {
    /// Creates an empty terminal multiplexer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new pane and focuses it immediately.
    pub fn open_pane(
        &mut self,
        title: impl Into<String>,
        cwd: impl Into<String>,
        split_axis: SplitAxis,
    ) -> PaneId {
        self.next_id = self.next_id.saturating_add(1);
        let id = PaneId(self.next_id);
        self.panes.insert(
            id,
            TerminalPane {
                id,
                title: title.into(),
                cwd: cwd.into(),
                split_axis,
                status: PaneStatus::Running,
            },
        );
        self.order.push(id);
        self.focused = Some(id);
        debug!(target: "terminal_pty", pane = id.0, "opened multiplexer pane");
        id
    }

    /// Switches focus directly to `pane_id`.
    pub fn focus(&mut self, pane_id: PaneId) -> Result<()> {
        if !self.panes.contains_key(&pane_id) {
            return Err(TerminalPtyError::NotFound(format!(
                "terminal pane {} not found",
                pane_id.0
            )));
        }
        self.focused = Some(pane_id);
        Ok(())
    }

    /// Cycles focus forward across open panes, wrapping around.
    pub fn focus_next(&mut self) -> Option<PaneId> {
        if self.order.is_empty() {
            return None;
        }
        let next_idx = match self.focused.and_then(|f| self.order.iter().position(|&id| id == f)) {
            Some(pos) => (pos + 1) % self.order.len(),
            None => 0,
        };
        let next = self.order[next_idx];
        self.focused = Some(next);
        Some(next)
    }

    /// Marks `pane_id` as exited with its process exit status.
    pub fn mark_exited(&mut self, pane_id: PaneId, code: i32) -> Result<()> {
        let pane = self.panes.get_mut(&pane_id).ok_or_else(|| {
            TerminalPtyError::NotFound(format!("terminal pane {} not found", pane_id.0))
        })?;
        pane.status = PaneStatus::Exited { code };
        Ok(())
    }

    /// Closes a pane and reassigns focus to an adjacent remaining pane when needed.
    pub fn close_pane(&mut self, pane_id: PaneId) -> Result<TerminalPane> {
        let removed = self.panes.remove(&pane_id).ok_or_else(|| {
            TerminalPtyError::NotFound(format!("terminal pane {} not found", pane_id.0))
        })?;
        self.order.retain(|&id| id != pane_id);
        if self.focused == Some(pane_id) {
            self.focused = self.order.last().copied();
        }
        Ok(removed)
    }

    /// Returns the currently focused pane ID, if any.
    #[must_use]
    pub fn focused(&self) -> Option<PaneId> {
        self.focused
    }

    /// Returns the pane record for `pane_id`.
    #[must_use]
    pub fn get(&self, pane_id: PaneId) -> Option<&TerminalPane> {
        self.panes.get(&pane_id)
    }

    /// Computes evenly distributed normalized layout rects across open panes.
    #[must_use]
    pub fn compute_layout(&self, primary_axis: SplitAxis) -> Vec<PaneRect> {
        let count = self.order.len();
        if count == 0 {
            return Vec::new();
        }
        let share = 1.0f32 / (count as f32);
        self.order
            .iter()
            .enumerate()
            .map(|(idx, &pane_id)| {
                let offset = (idx as f32) * share;
                match primary_axis {
                    SplitAxis::Vertical => PaneRect {
                        pane_id,
                        x: offset,
                        y: 0.0,
                        width: share,
                        height: 1.0,
                    },
                    SplitAxis::Horizontal => PaneRect {
                        pane_id,
                        x: 0.0,
                        y: offset,
                        width: 1.0,
                        height: share,
                    },
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_splits_focus_cycling_and_layout() -> Result<()> {
        let mut mux = MultiplexerEngine::new();
        let p1 = mux.open_pane("shell", "/repo", SplitAxis::Vertical);
        let p2 = mux.open_pane("cargo", "/repo", SplitAxis::Vertical);
        assert_eq!(mux.focused(), Some(p2));
        assert_eq!(mux.focus_next(), Some(p1));
        mux.mark_exited(p2, 0)?;
        assert_eq!(mux.get(p2).map(|p| p.status), Some(PaneStatus::Exited { code: 0 }));

        let layout = mux.compute_layout(SplitAxis::Vertical);
        assert_eq!(layout.len(), 2);
        assert!((layout[0].width - 0.5).abs() < 1e-6);

        mux.close_pane(p1)?;
        assert_eq!(mux.focused(), Some(p2));
        Ok(())
    }
}
