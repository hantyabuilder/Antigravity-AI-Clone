//! Module agent_orchestrator::coder::coder_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderStoreUnit {
    config: CoderStoreConfig,
    active: bool,
}

impl CoderStoreUnit {
    #[must_use]
    pub const fn new(config: CoderStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
