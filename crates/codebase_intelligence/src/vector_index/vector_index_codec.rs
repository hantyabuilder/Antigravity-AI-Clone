//! Module codebase_intelligence::vector_index::vector_index_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexCodecUnit {
    config: VectorIndexCodecConfig,
    active: bool,
}

impl VectorIndexCodecUnit {
    #[must_use]
    pub const fn new(config: VectorIndexCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
