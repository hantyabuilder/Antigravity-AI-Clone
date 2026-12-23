//! Module codebase_intelligence::repomap::repomap_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapDispatcherUnit {
    config: RepomapDispatcherConfig,
    active: bool,
}

impl RepomapDispatcherUnit {
    #[must_use]
    pub const fn new(config: RepomapDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
