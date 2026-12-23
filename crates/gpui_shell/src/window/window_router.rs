//! Module gpui_shell::window::window_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowRouterUnit {
    config: WindowRouterConfig,
    active: bool,
}

impl WindowRouterUnit {
    #[must_use]
    pub const fn new(config: WindowRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
