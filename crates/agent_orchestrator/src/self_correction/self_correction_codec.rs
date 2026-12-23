//! Module agent_orchestrator::self_correction::self_correction_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionCodecUnit {
    config: SelfCorrectionCodecConfig,
    active: bool,
}

impl SelfCorrectionCodecUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
