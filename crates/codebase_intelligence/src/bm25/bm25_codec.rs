//! Module codebase_intelligence::bm25::bm25_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25CodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25CodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25CodecUnit {
    config: Bm25CodecConfig,
    active: bool,
}

impl Bm25CodecUnit {
    #[must_use]
    pub const fn new(config: Bm25CodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
