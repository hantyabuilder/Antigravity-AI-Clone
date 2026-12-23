//! Module agent_orchestrator::architect::architect_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectBuilderUnit {
    config: ArchitectBuilderConfig,
    active: bool,
}

impl ArchitectBuilderUnit {
    #[must_use]
    pub const fn new(config: ArchitectBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
