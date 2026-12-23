//! Module agent_orchestrator::self_correction::self_correction_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionExecutorUnit {
    config: SelfCorrectionExecutorConfig,
    active: bool,
}

impl SelfCorrectionExecutorUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
