//! Module agent_orchestrator::planner::planner_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerParserUnit {
    config: PlannerParserConfig,
    active: bool,
}

impl PlannerParserUnit {
    #[must_use]
    pub const fn new(config: PlannerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
