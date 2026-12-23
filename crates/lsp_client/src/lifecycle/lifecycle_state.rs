//! Module lsp_client::lifecycle::lifecycle_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleStateUnit {
    config: LifecycleStateConfig,
    active: bool,
}

impl LifecycleStateUnit {
    #[must_use]
    pub const fn new(config: LifecycleStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
