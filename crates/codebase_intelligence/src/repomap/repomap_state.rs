//! Module codebase_intelligence::repomap::repomap_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapStateUnit {
    config: RepomapStateConfig,
    active: bool,
}

impl RepomapStateUnit {
    #[must_use]
    pub const fn new(config: RepomapStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
