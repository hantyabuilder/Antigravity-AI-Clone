//! Module agent_orchestrator::dag::dag_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagBuilderUnit {
    config: DagBuilderConfig,
    active: bool,
}

impl DagBuilderUnit {
    #[must_use]
    pub const fn new(config: DagBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
