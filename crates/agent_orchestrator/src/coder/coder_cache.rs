//! Module agent_orchestrator::coder::coder_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderCacheUnit {
    config: CoderCacheConfig,
    active: bool,
}

impl CoderCacheUnit {
    #[must_use]
    pub const fn new(config: CoderCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
