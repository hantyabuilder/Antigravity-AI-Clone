//! Module lsp_client::lifecycle::lifecycle_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleSchedulerUnit {
    config: LifecycleSchedulerConfig,
    active: bool,
}

impl LifecycleSchedulerUnit {
    #[must_use]
    pub const fn new(config: LifecycleSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
