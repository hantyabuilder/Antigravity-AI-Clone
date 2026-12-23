//! Module browser_subagent::screencast::screencast_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastBuilderUnit {
    config: ScreencastBuilderConfig,
    active: bool,
}

impl ScreencastBuilderUnit {
    #[must_use]
    pub const fn new(config: ScreencastBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
