//! Module agent_orchestrator::self_correction::self_correction_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionDispatcherUnit {
    config: SelfCorrectionDispatcherConfig,
    active: bool,
}

impl SelfCorrectionDispatcherUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
