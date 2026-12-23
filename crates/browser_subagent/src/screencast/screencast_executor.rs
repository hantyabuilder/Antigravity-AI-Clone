//! Module browser_subagent::screencast::screencast_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastExecutorUnit {
    config: ScreencastExecutorConfig,
    active: bool,
}

impl ScreencastExecutorUnit {
    #[must_use]
    pub const fn new(config: ScreencastExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
