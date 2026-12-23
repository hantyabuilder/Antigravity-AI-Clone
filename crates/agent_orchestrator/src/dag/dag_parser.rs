//! Module agent_orchestrator::dag::dag_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagParserUnit {
    config: DagParserConfig,
    active: bool,
}

impl DagParserUnit {
    #[must_use]
    pub const fn new(config: DagParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
