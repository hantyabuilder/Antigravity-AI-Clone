//! Module gpui_shell::theme::theme_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemePlannerUnit {
    config: ThemePlannerConfig,
    active: bool,
}

impl ThemePlannerUnit {
    #[must_use]
    pub const fn new(config: ThemePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
