//! Module gpui_shell::taffy_layout::taffy_layout_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutPlannerUnit {
    config: TaffyLayoutPlannerConfig,
    active: bool,
}

impl TaffyLayoutPlannerUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
