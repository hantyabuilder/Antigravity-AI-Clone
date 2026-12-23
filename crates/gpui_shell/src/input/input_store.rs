//! Module gpui_shell::input::input_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputStoreUnit {
    config: InputStoreConfig,
    active: bool,
}

impl InputStoreUnit {
    #[must_use]
    pub const fn new(config: InputStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
