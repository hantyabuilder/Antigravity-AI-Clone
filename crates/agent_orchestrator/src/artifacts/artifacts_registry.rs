//! Module agent_orchestrator::artifacts::artifacts_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsRegistryUnit {
    config: ArtifactsRegistryConfig,
    active: bool,
}

impl ArtifactsRegistryUnit {
    #[must_use]
    pub const fn new(config: ArtifactsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
