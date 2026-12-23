//! Module codebase_intelligence::indexing::indexing_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingCodecUnit {
    config: IndexingCodecConfig,
    active: bool,
}

impl IndexingCodecUnit {
    #[must_use]
    pub const fn new(config: IndexingCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
