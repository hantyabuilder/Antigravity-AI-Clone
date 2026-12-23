//! Module codebase_intelligence::bm25::bm25_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25ExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25ExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25ExecutorUnit {
    config: Bm25ExecutorConfig,
    active: bool,
}

impl Bm25ExecutorUnit {
    #[must_use]
    pub const fn new(config: Bm25ExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
