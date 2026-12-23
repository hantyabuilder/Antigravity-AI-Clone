//! Module editor_core::ghost_text::cycle_next.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CycleNextConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CycleNextConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CycleNextUnit {
    config: CycleNextConfig,
    active: bool,
}

impl CycleNextUnit {
    #[must_use]
    pub const fn new(config: CycleNextConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
