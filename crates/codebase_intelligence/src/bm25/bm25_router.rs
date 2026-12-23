//! Module codebase_intelligence::bm25::bm25_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25RouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25RouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25RouterUnit {
    config: Bm25RouterConfig,
    active: bool,
}

impl Bm25RouterUnit {
    #[must_use]
    pub const fn new(config: Bm25RouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
