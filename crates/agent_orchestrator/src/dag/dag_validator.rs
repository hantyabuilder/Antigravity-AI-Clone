//! Module agent_orchestrator::dag::dag_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagValidatorUnit {
    config: DagValidatorConfig,
    active: bool,
}

impl DagValidatorUnit {
    #[must_use]
    pub const fn new(config: DagValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
