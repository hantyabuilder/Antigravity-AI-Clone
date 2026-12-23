//! Module editor_core::search::wrap_around.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrapAroundConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WrapAroundConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WrapAroundUnit {
    config: WrapAroundConfig,
    active: bool,
}

impl WrapAroundUnit {
    #[must_use]
    pub const fn new(config: WrapAroundConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
