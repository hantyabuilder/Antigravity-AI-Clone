//! Module gpui_shell::focus::focus_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusRouterUnit {
    config: FocusRouterConfig,
    active: bool,
}

impl FocusRouterUnit {
    #[must_use]
    pub const fn new(config: FocusRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
