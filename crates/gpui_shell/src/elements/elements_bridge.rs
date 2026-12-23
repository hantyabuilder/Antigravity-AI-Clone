//! Module gpui_shell::elements::elements_bridge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsBridgeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsBridgeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsBridgeUnit {
    config: ElementsBridgeConfig,
    active: bool,
}

impl ElementsBridgeUnit {
    #[must_use]
    pub const fn new(config: ElementsBridgeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
