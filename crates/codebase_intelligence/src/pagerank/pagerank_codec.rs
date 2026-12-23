//! Module codebase_intelligence::pagerank::pagerank_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankCodecUnit {
    config: PagerankCodecConfig,
    active: bool,
}

impl PagerankCodecUnit {
    #[must_use]
    pub const fn new(config: PagerankCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
