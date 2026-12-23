//! Module llm_router::streaming::replay_tee.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayTeeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReplayTeeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReplayTeeUnit {
    config: ReplayTeeConfig,
    active: bool,
}

impl ReplayTeeUnit {
    #[must_use]
    pub const fn new(config: ReplayTeeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
