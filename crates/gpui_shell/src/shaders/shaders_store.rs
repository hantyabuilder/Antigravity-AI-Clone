//! Module gpui_shell::shaders::shaders_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersStoreUnit {
    config: ShadersStoreConfig,
    active: bool,
}

impl ShadersStoreUnit {
    #[must_use]
    pub const fn new(config: ShadersStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
