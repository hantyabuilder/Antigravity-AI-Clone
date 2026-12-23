//! Module agent_orchestrator::tester::tester_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterCacheUnit {
    config: TesterCacheConfig,
    active: bool,
}

impl TesterCacheUnit {
    #[must_use]
    pub const fn new(config: TesterCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
