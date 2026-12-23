//! Module browser_subagent::chromium::chromium_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumCodecUnit {
    config: ChromiumCodecConfig,
    active: bool,
}

impl ChromiumCodecUnit {
    #[must_use]
    pub const fn new(config: ChromiumCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
