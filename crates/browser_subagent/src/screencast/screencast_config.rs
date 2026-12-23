//! Module browser_subagent::screencast::screencast_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastConfigUnit {
    config: ScreencastConfigConfig,
    active: bool,
}

impl ScreencastConfigUnit {
    #[must_use]
    pub const fn new(config: ScreencastConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
