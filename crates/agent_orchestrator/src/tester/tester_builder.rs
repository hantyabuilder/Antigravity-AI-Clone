//! Module agent_orchestrator::tester::tester_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterBuilderUnit {
    config: TesterBuilderConfig,
    active: bool,
}

impl TesterBuilderUnit {
    #[must_use]
    pub const fn new(config: TesterBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
