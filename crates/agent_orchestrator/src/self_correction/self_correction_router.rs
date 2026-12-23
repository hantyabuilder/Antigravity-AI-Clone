//! Module agent_orchestrator::self_correction::self_correction_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionRouterUnit {
    config: SelfCorrectionRouterConfig,
    active: bool,
}

impl SelfCorrectionRouterUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
