//! Module agent_orchestrator::artifacts::artifacts_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsCodecUnit {
    config: ArtifactsCodecConfig,
    active: bool,
}

impl ArtifactsCodecUnit {
    #[must_use]
    pub const fn new(config: ArtifactsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
