//! Module agent_orchestrator::artifacts::artifacts_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsBuilderUnit {
    config: ArtifactsBuilderConfig,
    active: bool,
}

impl ArtifactsBuilderUnit {
    #[must_use]
    pub const fn new(config: ArtifactsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
