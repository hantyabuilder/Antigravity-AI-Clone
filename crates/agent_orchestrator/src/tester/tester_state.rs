//! Module agent_orchestrator::tester::tester_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterStateUnit {
    config: TesterStateConfig,
    active: bool,
}

impl TesterStateUnit {
    #[must_use]
    pub const fn new(config: TesterStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
