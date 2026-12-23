//! Module editor_core::encoding::trailing_ws.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrailingWsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TrailingWsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TrailingWsUnit {
    config: TrailingWsConfig,
    active: bool,
}

impl TrailingWsUnit {
    #[must_use]
    pub const fn new(config: TrailingWsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
