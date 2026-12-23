//! Module editor_core::diff::three_way.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreeWayConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThreeWayConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThreeWayUnit {
    config: ThreeWayConfig,
    active: bool,
}

impl ThreeWayUnit {
    #[must_use]
    pub const fn new(config: ThreeWayConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
