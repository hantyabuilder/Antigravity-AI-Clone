//! Module agent_orchestrator::artifacts::artifacts_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsCacheUnit {
    config: ArtifactsCacheConfig,
    active: bool,
}

impl ArtifactsCacheUnit {
    #[must_use]
    pub const fn new(config: ArtifactsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
