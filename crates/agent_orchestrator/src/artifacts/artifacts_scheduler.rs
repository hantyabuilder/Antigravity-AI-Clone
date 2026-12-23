//! Module agent_orchestrator::artifacts::artifacts_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsSchedulerUnit {
    config: ArtifactsSchedulerConfig,
    active: bool,
}

impl ArtifactsSchedulerUnit {
    #[must_use]
    pub const fn new(config: ArtifactsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
