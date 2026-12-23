//! Module terminal_pty::rendering::rendering_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingStoreUnit {
    config: RenderingStoreConfig,
    active: bool,
}

impl RenderingStoreUnit {
    #[must_use]
    pub const fn new(config: RenderingStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
