//! Module agent_orchestrator::reviewer::reviewer_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerCodecUnit {
    config: ReviewerCodecConfig,
    active: bool,
}

impl ReviewerCodecUnit {
    #[must_use]
    pub const fn new(config: ReviewerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
