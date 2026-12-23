//! Module terminal_pty::rendering::rendering_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingRegistryUnit {
    config: RenderingRegistryConfig,
    active: bool,
}

impl RenderingRegistryUnit {
    #[must_use]
    pub const fn new(config: RenderingRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
