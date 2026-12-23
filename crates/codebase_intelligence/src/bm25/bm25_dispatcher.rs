//! Module codebase_intelligence::bm25::bm25_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25DispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25DispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25DispatcherUnit {
    config: Bm25DispatcherConfig,
    active: bool,
}

impl Bm25DispatcherUnit {
    #[must_use]
    pub const fn new(config: Bm25DispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
