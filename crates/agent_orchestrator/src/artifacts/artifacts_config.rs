//! Module agent_orchestrator::artifacts::artifacts_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsConfigUnit {
    config: ArtifactsConfigConfig,
    active: bool,
}

impl ArtifactsConfigUnit {
    #[must_use]
    pub const fn new(config: ArtifactsConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
