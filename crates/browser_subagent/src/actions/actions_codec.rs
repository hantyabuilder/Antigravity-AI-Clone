//! Module browser_subagent::actions::actions_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsCodecUnit {
    config: ActionsCodecConfig,
    active: bool,
}

impl ActionsCodecUnit {
    #[must_use]
    pub const fn new(config: ActionsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
