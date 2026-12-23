//! Module browser_subagent::screencast::screencast_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastStateUnit {
    config: ScreencastStateConfig,
    active: bool,
}

impl ScreencastStateUnit {
    #[must_use]
    pub const fn new(config: ScreencastStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
