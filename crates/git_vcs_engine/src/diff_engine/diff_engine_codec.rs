//! Module git_vcs_engine::diff_engine::diff_engine_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineCodecUnit {
    config: DiffEngineCodecConfig,
    active: bool,
}

impl DiffEngineCodecUnit {
    #[must_use]
    pub const fn new(config: DiffEngineCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
