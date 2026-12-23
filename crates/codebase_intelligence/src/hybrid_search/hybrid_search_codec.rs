//! Module codebase_intelligence::hybrid_search::hybrid_search_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchCodecUnit {
    config: HybridSearchCodecConfig,
    active: bool,
}

impl HybridSearchCodecUnit {
    #[must_use]
    pub const fn new(config: HybridSearchCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
