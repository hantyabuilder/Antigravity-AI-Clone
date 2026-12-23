//! Module editor_core::multibuffer::singleton.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SingletonConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SingletonConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SingletonUnit {
    config: SingletonConfig,
    active: bool,
}

impl SingletonUnit {
    #[must_use]
    pub const fn new(config: SingletonConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
