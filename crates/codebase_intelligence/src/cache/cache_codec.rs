//! Module codebase_intelligence::cache::cache_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheCodecUnit {
    config: CacheCodecConfig,
    active: bool,
}

impl CacheCodecUnit {
    #[must_use]
    pub const fn new(config: CacheCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
