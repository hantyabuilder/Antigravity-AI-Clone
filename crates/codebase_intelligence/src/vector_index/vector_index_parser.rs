//! Module codebase_intelligence::vector_index::vector_index_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexParserUnit {
    config: VectorIndexParserConfig,
    active: bool,
}

impl VectorIndexParserUnit {
    #[must_use]
    pub const fn new(config: VectorIndexParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
