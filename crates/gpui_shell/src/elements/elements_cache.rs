//! Module gpui_shell::elements::elements_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsCacheUnit {
    config: ElementsCacheConfig,
    active: bool,
}

impl ElementsCacheUnit {
    #[must_use]
    pub const fn new(config: ElementsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
