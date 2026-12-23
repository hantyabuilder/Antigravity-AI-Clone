//! Module editor_core::diagnostics::hover_bridge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoverBridgeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HoverBridgeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HoverBridgeUnit {
    config: HoverBridgeConfig,
    active: bool,
}

impl HoverBridgeUnit {
    #[must_use]
    pub const fn new(config: HoverBridgeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
