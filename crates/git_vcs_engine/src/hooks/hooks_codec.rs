//! Module git_vcs_engine::hooks::hooks_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksCodecUnit {
    config: HooksCodecConfig,
    active: bool,
}

impl HooksCodecUnit {
    #[must_use]
    pub const fn new(config: HooksCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
