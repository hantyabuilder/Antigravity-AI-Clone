//! Module browser_subagent::screencast::screencast_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastCodecUnit {
    config: ScreencastCodecConfig,
    active: bool,
}

impl ScreencastCodecUnit {
    #[must_use]
    pub const fn new(config: ScreencastCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
