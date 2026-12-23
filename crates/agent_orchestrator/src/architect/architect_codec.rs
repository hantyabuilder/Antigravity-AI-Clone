//! Module agent_orchestrator::architect::architect_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectCodecUnit {
    config: ArchitectCodecConfig,
    active: bool,
}

impl ArchitectCodecUnit {
    #[must_use]
    pub const fn new(config: ArchitectCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
