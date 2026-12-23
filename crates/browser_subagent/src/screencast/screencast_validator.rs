//! Module browser_subagent::screencast::screencast_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastValidatorUnit {
    config: ScreencastValidatorConfig,
    active: bool,
}

impl ScreencastValidatorUnit {
    #[must_use]
    pub const fn new(config: ScreencastValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
