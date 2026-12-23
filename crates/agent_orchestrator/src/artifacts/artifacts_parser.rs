//! Module agent_orchestrator::artifacts::artifacts_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactsParserUnit {
    config: ArtifactsParserConfig,
    active: bool,
}

impl ArtifactsParserUnit {
    #[must_use]
    pub const fn new(config: ArtifactsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
