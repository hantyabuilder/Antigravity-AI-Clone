//! Module agent_orchestrator::coder::coder_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderCodecUnit {
    config: CoderCodecConfig,
    active: bool,
}

impl CoderCodecUnit {
    #[must_use]
    pub const fn new(config: CoderCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
