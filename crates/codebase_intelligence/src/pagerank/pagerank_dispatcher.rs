//! Module codebase_intelligence::pagerank::pagerank_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankDispatcherUnit {
    config: PagerankDispatcherConfig,
    active: bool,
}

impl PagerankDispatcherUnit {
    #[must_use]
    pub const fn new(config: PagerankDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
