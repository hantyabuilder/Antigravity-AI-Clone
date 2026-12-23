//! Module agent_orchestrator::artifacts::artifacts_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsStoreUnit {
    config: ArtifactsStoreConfig,
    active: bool,
}

impl ArtifactsStoreUnit {
    #[must_use]
    pub const fn new(config: ArtifactsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
