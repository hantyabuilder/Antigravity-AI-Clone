//! Module gpui_shell::input::input_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputRegistryUnit {
    config: InputRegistryConfig,
    active: bool,
}

impl InputRegistryUnit {
    #[must_use]
    pub const fn new(config: InputRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
