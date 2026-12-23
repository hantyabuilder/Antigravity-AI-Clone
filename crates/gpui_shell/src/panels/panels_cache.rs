//! Module gpui_shell::panels::panels_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsCacheUnit {
    config: PanelsCacheConfig,
    active: bool,
}

impl PanelsCacheUnit {
    #[must_use]
    pub const fn new(config: PanelsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
