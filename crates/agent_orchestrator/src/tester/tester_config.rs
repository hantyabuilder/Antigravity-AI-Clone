//! Module agent_orchestrator::tester::tester_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterConfigUnit {
    config: TesterConfigConfig,
    active: bool,
}

impl TesterConfigUnit {
    #[must_use]
    pub const fn new(config: TesterConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
