//! Module lsp_client::lifecycle::lifecycle_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleExecutorUnit {
    config: LifecycleExecutorConfig,
    active: bool,
}

impl LifecycleExecutorUnit {
    #[must_use]
    pub const fn new(config: LifecycleExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
