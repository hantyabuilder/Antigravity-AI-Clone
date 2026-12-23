//! Module browser_subagent::chromium::chromium_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumExecutorUnit {
    config: ChromiumExecutorConfig,
    active: bool,
}

impl ChromiumExecutorUnit {
    #[must_use]
    pub const fn new(config: ChromiumExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
