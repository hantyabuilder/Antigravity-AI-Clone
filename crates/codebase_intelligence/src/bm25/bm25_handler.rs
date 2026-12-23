//! Module codebase_intelligence::bm25::bm25_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25HandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25HandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25HandlerUnit {
    config: Bm25HandlerConfig,
    active: bool,
}

impl Bm25HandlerUnit {
    #[must_use]
    pub const fn new(config: Bm25HandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
