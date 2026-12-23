//! Module agent_orchestrator::reviewer::reviewer_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerDispatcherUnit {
    config: ReviewerDispatcherConfig,
    active: bool,
}

impl ReviewerDispatcherUnit {
    #[must_use]
    pub const fn new(config: ReviewerDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
