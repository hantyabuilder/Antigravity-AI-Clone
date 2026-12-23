//! Module codebase_intelligence::repomap::repomap_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapCodecUnit {
    config: RepomapCodecConfig,
    active: bool,
}

impl RepomapCodecUnit {
    #[must_use]
    pub const fn new(config: RepomapCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
