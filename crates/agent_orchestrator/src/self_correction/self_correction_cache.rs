//! Module agent_orchestrator::self_correction::self_correction_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionCacheUnit {
    config: SelfCorrectionCacheConfig,
    active: bool,
}

impl SelfCorrectionCacheUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
