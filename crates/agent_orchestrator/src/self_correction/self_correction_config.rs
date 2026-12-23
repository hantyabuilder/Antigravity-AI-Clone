//! Module agent_orchestrator::self_correction::self_correction_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionConfigUnit {
    config: SelfCorrectionConfigConfig,
    active: bool,
}

impl SelfCorrectionConfigUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
