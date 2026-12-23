//! Module agent_orchestrator::tester::tester_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterStoreUnit {
    config: TesterStoreConfig,
    active: bool,
}

impl TesterStoreUnit {
    #[must_use]
    pub const fn new(config: TesterStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
