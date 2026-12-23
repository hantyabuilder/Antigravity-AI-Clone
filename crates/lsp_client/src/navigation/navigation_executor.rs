//! Module lsp_client::navigation::navigation_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationExecutorUnit {
    config: NavigationExecutorConfig,
    active: bool,
}

impl NavigationExecutorUnit {
    #[must_use]
    pub const fn new(config: NavigationExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
