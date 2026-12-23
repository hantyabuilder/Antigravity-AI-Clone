//! Module gpui_shell::focus::focus_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusPlannerUnit {
    config: FocusPlannerConfig,
    active: bool,
}

impl FocusPlannerUnit {
    #[must_use]
    pub const fn new(config: FocusPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
