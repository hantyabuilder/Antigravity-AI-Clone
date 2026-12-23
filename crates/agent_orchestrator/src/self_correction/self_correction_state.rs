//! Module agent_orchestrator::self_correction::self_correction_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionStateUnit {
    config: SelfCorrectionStateConfig,
    active: bool,
}

impl SelfCorrectionStateUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
