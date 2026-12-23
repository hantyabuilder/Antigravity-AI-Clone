//! Module gpui_shell::panels::panels_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsPlannerUnit {
    config: PanelsPlannerConfig,
    active: bool,
}

impl PanelsPlannerUnit {
    #[must_use]
    pub const fn new(config: PanelsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
