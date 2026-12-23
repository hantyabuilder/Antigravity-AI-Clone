//! Module llm_router::gemini::context_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ContextCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ContextCacheUnit {
    config: ContextCacheConfig,
    active: bool,
}

impl ContextCacheUnit {
    #[must_use]
    pub const fn new(config: ContextCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
