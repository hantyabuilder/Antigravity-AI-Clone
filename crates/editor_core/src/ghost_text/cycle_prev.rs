//! Module editor_core::ghost_text::cycle_prev.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CyclePrevConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CyclePrevConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CyclePrevUnit {
    config: CyclePrevConfig,
    active: bool,
}

impl CyclePrevUnit {
    #[must_use]
    pub const fn new(config: CyclePrevConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
