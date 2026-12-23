//! Module browser_subagent::chromium::chromium_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumValidatorUnit {
    config: ChromiumValidatorConfig,
    active: bool,
}

impl ChromiumValidatorUnit {
    #[must_use]
    pub const fn new(config: ChromiumValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
