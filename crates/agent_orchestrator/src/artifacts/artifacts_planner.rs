//! Module agent_orchestrator::artifacts::artifacts_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsPlannerUnit {
    config: ArtifactsPlannerConfig,
    active: bool,
}

impl ArtifactsPlannerUnit {
    #[must_use]
    pub const fn new(config: ArtifactsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
