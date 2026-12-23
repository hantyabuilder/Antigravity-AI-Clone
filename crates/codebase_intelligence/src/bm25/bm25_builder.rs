//! Module codebase_intelligence::bm25::bm25_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25BuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25BuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25BuilderUnit {
    config: Bm25BuilderConfig,
    active: bool,
}

impl Bm25BuilderUnit {
    #[must_use]
    pub const fn new(config: Bm25BuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
