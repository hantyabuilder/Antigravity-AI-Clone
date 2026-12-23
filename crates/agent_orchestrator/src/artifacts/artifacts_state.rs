//! Module agent_orchestrator::artifacts::artifacts_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsStateUnit {
    config: ArtifactsStateConfig,
    active: bool,
}

impl ArtifactsStateUnit {
    #[must_use]
    pub const fn new(config: ArtifactsStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
