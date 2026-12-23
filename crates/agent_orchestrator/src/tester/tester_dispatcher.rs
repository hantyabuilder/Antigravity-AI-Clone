//! Module agent_orchestrator::tester::tester_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterDispatcherUnit {
    config: TesterDispatcherConfig,
    active: bool,
}

impl TesterDispatcherUnit {
    #[must_use]
    pub const fn new(config: TesterDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
