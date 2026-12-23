//! Module agent_orchestrator::architect::architect_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectExecutorUnit {
    config: ArchitectExecutorConfig,
    active: bool,
}

impl ArchitectExecutorUnit {
    #[must_use]
    pub const fn new(config: ArchitectExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
