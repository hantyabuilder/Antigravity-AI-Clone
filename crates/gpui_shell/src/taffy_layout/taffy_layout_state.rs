//! Module `gpui_shell::taffy_layout::taffy_layout_state`.
//!
//! Domain responsibility: dirty-subtree tracking, cached flexbox layout pass
//! counters, and root viewport constraint caching for `taffy_layout`.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::taffy_layout::taffy_layout_config::TaffyLayoutConfig;

/// Synchronization state of the Taffy UI layout tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutSyncPhase {
    #[default]
    Clean,
    DirtySubtree,
    FullRelayoutRequired,
}

/// Mutable state holding dirty node IDs and last computed viewport pass metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaffyLayoutState {
    pub phase: LayoutSyncPhase,
    pub dirty_nodes: BTreeSet<u64>,
    pub viewport_width_px: f32,
    pub viewport_height_px: f32,
    pub scale_factor: f32,
    pub layout_pass_count: u64,
}

impl TaffyLayoutState {
    /// Initializes layout state validated against `config`.
    pub fn new(
        config: &TaffyLayoutConfig,
        viewport_width_px: f32,
        viewport_height_px: f32,
        scale_factor: f32,
    ) -> Result<Self> {
        config.validate()?;
        if !viewport_width_px.is_finite()
            || !viewport_height_px.is_finite()
            || viewport_width_px <= 0.0
            || viewport_height_px <= 0.0
        {
            return Err(GpuiShellError::InvalidState(
                "layout viewport dimensions must be finite and positive".to_owned(),
            ));
        }
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "layout scale_factor must be finite and positive".to_owned(),
            ));
        }
        Ok(Self {
            phase: LayoutSyncPhase::FullRelayoutRequired,
            dirty_nodes: BTreeSet::new(),
            viewport_width_px,
            viewport_height_px,
            scale_factor,
            layout_pass_count: 0,
        })
    }

    /// Marks an individual layout node dirty for the upcoming layout pass.
    pub fn mark_node_dirty(&mut self, node_id: u64) {
        self.dirty_nodes.insert(node_id);
        if self.phase == LayoutSyncPhase::Clean {
            self.phase = LayoutSyncPhase::DirtySubtree;
        }
    }

    /// Updates root viewport bounds and marks a full relayout when size or scale changed.
    pub fn update_viewport(&mut self, width_px: f32, height_px: f32, scale_factor: f32) -> Result<()> {
        if !width_px.is_finite() || !height_px.is_finite() || width_px <= 0.0 || height_px <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "viewport width and height must be finite and positive".to_owned(),
            ));
        }
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "scale_factor must be finite and positive".to_owned(),
            ));
        }
        if (self.viewport_width_px - width_px).abs() > 0.01
            || (self.viewport_height_px - height_px).abs() > 0.01
            || (self.scale_factor - scale_factor).abs() > 0.001
        {
            self.viewport_width_px = width_px;
            self.viewport_height_px = height_px;
            self.scale_factor = scale_factor;
            self.phase = LayoutSyncPhase::FullRelayoutRequired;
        }
        Ok(())
    }

    /// Clears dirty nodes after finishing a layout calculation pass.
    pub fn finish_layout_pass(&mut self) -> u64 {
        self.dirty_nodes.clear();
        self.phase = LayoutSyncPhase::Clean;
        self.layout_pass_count = self.layout_pass_count.saturating_add(1);
        self.layout_pass_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_dirty_nodes_and_full_relayout_transitions() {
        let mut st = TaffyLayoutState::new(&TaffyLayoutConfig::default(), 1200.0, 800.0, 2.0).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert_eq!(state.finish_layout_pass(), 1);
            assert_eq!(state.phase, LayoutSyncPhase::Clean);
            state.mark_node_dirty(42);
            assert_eq!(state.phase, LayoutSyncPhase::DirtySubtree);
            assert!(state.update_viewport(1400.0, 900.0, 2.0).is_ok());
            assert_eq!(state.phase, LayoutSyncPhase::FullRelayoutRequired);
        }
    }
}
