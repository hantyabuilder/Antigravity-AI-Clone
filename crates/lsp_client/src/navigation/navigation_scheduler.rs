//! Module lsp_client::navigation::navigation_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationSchedulerUnit {
    config: NavigationSchedulerConfig,
    active: bool,
}

impl NavigationSchedulerUnit {
    #[must_use]
    pub const fn new(config: NavigationSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
