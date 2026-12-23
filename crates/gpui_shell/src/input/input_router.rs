//! Module gpui_shell::input::input_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputRouterUnit {
    config: InputRouterConfig,
    active: bool,
}

impl InputRouterUnit {
    #[must_use]
    pub const fn new(config: InputRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
