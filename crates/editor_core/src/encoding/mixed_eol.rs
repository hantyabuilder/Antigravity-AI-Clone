//! Module editor_core::encoding::mixed_eol.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MixedEolConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MixedEolConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MixedEolUnit {
    config: MixedEolConfig,
    active: bool,
}

impl MixedEolUnit {
    #[must_use]
    pub const fn new(config: MixedEolConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
