//! Module agent_orchestrator::dag::dag_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagRegistryUnit {
    config: DagRegistryConfig,
    active: bool,
}

impl DagRegistryUnit {
    #[must_use]
    pub const fn new(config: DagRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
