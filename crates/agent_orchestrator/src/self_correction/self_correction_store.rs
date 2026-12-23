//! Module agent_orchestrator::self_correction::self_correction_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionStoreUnit {
    config: SelfCorrectionStoreConfig,
    active: bool,
}

impl SelfCorrectionStoreUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
