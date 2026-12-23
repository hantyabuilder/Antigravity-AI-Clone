//! Module gpui_shell::focus::focus_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusCacheUnit {
    config: FocusCacheConfig,
    active: bool,
}

impl FocusCacheUnit {
    #[must_use]
    pub const fn new(config: FocusCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
