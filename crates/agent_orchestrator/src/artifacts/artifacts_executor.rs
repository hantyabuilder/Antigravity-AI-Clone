//! Module agent_orchestrator::artifacts::artifacts_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsExecutorUnit {
    config: ArtifactsExecutorConfig,
    active: bool,
}

impl ArtifactsExecutorUnit {
    #[must_use]
    pub const fn new(config: ArtifactsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
