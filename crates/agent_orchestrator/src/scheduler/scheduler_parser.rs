//! Module agent_orchestrator::scheduler::scheduler_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerParserUnit {
    config: SchedulerParserConfig,
    active: bool,
}

impl SchedulerParserUnit {
    #[must_use]
    pub const fn new(config: SchedulerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
