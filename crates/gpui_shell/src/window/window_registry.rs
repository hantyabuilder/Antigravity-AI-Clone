//! Module gpui_shell::window::window_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowRegistryUnit {
    config: WindowRegistryConfig,
    active: bool,
}

impl WindowRegistryUnit {
    #[must_use]
    pub const fn new(config: WindowRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
