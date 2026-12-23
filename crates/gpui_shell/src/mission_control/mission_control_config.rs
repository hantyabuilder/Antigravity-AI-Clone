//! Module `gpui_shell::mission_control::mission_control_config`.
//!
//! Domain responsibility: Mission Control dashboard retention caps, timeline
//! refresh throttling, cost display toggles, and approval-bell preferences.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Display and event-retention preferences for the Mission Control dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlConfig {
    pub max_timeline_events: usize,
    pub max_visible_agent_lanes: usize,
    pub refresh_debounce_ms: u64,
    pub show_token_costs_usd: bool,
    pub auto_expand_pending_approvals: bool,
    pub collapse_completed_subtasks: bool,
}

impl Default for MissionControlConfig {
    fn default() -> Self {
        Self {
            max_timeline_events: 500,
            max_visible_agent_lanes: 8,
            refresh_debounce_ms: 50,
            show_token_costs_usd: true,
            auto_expand_pending_approvals: true,
            collapse_completed_subtasks: false,
        }
    }
}

impl MissionControlConfig {
    /// Validates non-zero event retention, visible lane counts, and debounce bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_timeline_events == 0 || self.max_visible_agent_lanes == 0 {
            return Err(GpuiShellError::InvalidState(
                "mission control max_timeline_events and max_visible_agent_lanes must be > 0"
                    .to_owned(),
            ));
        }
        if self.refresh_debounce_ms == 0 || self.refresh_debounce_ms > 5_000 {
            return Err(GpuiShellError::InvalidState(
                "mission control refresh_debounce_ms must be within 1..=5000".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_mission_control_dashboard_bounds() -> Result<()> {
        MissionControlConfig::default().validate()?;

        let bad_events = MissionControlConfig {
            max_timeline_events: 0,
            ..MissionControlConfig::default()
        };
        assert!(bad_events.validate().is_err());
        Ok(())
    }
}
