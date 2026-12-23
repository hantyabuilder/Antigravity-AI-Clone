//! Module `gpui_shell::panels::panels_types`.
//!
//! Domain responsibility: dock layout presets, workspace panel proportion constraints,
//! split-group descriptors, and tab-close prompt decisions for [`crate::panels`].

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::panels::panels_engine::DockZone;

/// Named workspace arrangement toggling which auxiliary docks are visible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WorkspaceLayoutPreset {
    /// Standard code editor with file tree left dock and agent mission pane right.
    #[default]
    IdeStandard,
    /// Full-width code focus hiding side and bottom docks.
    ZenEditor,
    /// Agent-first view emphasizing Mission Control, terminal PTY, and diff preview.
    AgentMissionControl,
}

/// Minimum central editor dimensions reserved regardless of dock pane sizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelBudgetSpec {
    pub min_center_width_px: u32,
    pub min_center_height_px: u32,
    pub splitter_handle_px: u32,
    pub max_tabs_before_overflow: usize,
}

impl Default for PanelBudgetSpec {
    fn default() -> Self {
        Self {
            min_center_width_px: 360,
            min_center_height_px: 200,
            splitter_handle_px: 4,
            max_tabs_before_overflow: 24,
        }
    }
}

impl PanelBudgetSpec {
    /// Validates layout budget invariants.
    pub fn validate(&self) -> Result<()> {
        if self.min_center_width_px < 120 || self.min_center_height_px < 80 {
            return Err(GpuiShellError::InvalidState(
                "center panel minimum dimensions are too small".to_owned(),
            ));
        }
        if self.max_tabs_before_overflow == 0 {
            return Err(GpuiShellError::InvalidState(
                "max_tabs_before_overflow must be positive".to_owned(),
            ));
        }
        Ok(())
    }

    /// Computes remaining width for the central editor pane given left and right dock widths.
    #[must_use]
    pub fn remaining_center_width(&self, total_width_px: u32, left_px: u32, right_px: u32) -> u32 {
        total_width_px
            .saturating_sub(left_px)
            .saturating_sub(right_px)
    }

    /// Clamps a requested resize on `zone` so the center editor preserves its minimum size.
    #[must_use]
    pub fn clamp_dock_size(
        &self,
        zone: DockZone,
        viewport_width: u32,
        viewport_height: u32,
        opposite_dock_px: u32,
        requested_px: u32,
    ) -> u32 {
        let max_allowed = match zone {
            DockZone::Left | DockZone::Right => viewport_width
                .saturating_sub(self.min_center_width_px)
                .saturating_sub(opposite_dock_px),
            DockZone::Bottom => viewport_height.saturating_sub(self.min_center_height_px),
        };
        requested_px.min(max_allowed)
    }
}

/// Action required when closing a tab inside an editor tab group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabCloseOutcome {
    ClosedImmediately,
    BlockedPinned,
    PromptSaveDirty,
}

/// Evaluates whether a tab can close immediately or needs save confirmation.
#[must_use]
pub const fn evaluate_tab_close(dirty: bool, pinned: bool, force: bool) -> TabCloseOutcome {
    if pinned && !force {
        TabCloseOutcome::BlockedPinned
    } else if dirty && !force {
        TabCloseOutcome::PromptSaveDirty
    } else {
        TabCloseOutcome::ClosedImmediately
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_dock_sizes_to_protect_center_viewport() -> Result<()> {
        let budget = PanelBudgetSpec::default();
        budget.validate()?;
        let clamped = budget.clamp_dock_size(DockZone::Left, 1280, 800, 320, 900);
        // 1280 - 360 - 320 = 600
        assert_eq!(clamped, 600);
        assert_eq!(
            evaluate_tab_close(true, false, false),
            TabCloseOutcome::PromptSaveDirty
        );
        assert_eq!(
            evaluate_tab_close(false, true, false),
            TabCloseOutcome::BlockedPinned
        );
        Ok(())
    }
}
