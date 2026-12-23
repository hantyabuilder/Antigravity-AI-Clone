//! Module agent_orchestrator::subagents::subagents_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsMetricsUnit {
    config: SubagentsMetricsConfig,
    active: bool,
}

impl SubagentsMetricsUnit {
    #[must_use]
    pub const fn new(config: SubagentsMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
