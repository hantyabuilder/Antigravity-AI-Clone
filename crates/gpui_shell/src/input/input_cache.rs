//! Module gpui_shell::input::input_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputCacheUnit {
    config: InputCacheConfig,
    active: bool,
}

impl InputCacheUnit {
    #[must_use]
    pub const fn new(config: InputCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
