//! Module gpui_shell::window::window_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowStoreUnit {
    config: WindowStoreConfig,
    active: bool,
}

impl WindowStoreUnit {
    #[must_use]
    pub const fn new(config: WindowStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
