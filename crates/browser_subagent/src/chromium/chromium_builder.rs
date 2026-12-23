//! Module browser_subagent::chromium::chromium_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumBuilderUnit {
    config: ChromiumBuilderConfig,
    active: bool,
}

impl ChromiumBuilderUnit {
    #[must_use]
    pub const fn new(config: ChromiumBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
