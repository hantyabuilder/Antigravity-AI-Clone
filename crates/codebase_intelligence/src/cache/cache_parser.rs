//! Module codebase_intelligence::cache::cache_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheParserUnit {
    config: CacheParserConfig,
    active: bool,
}

impl CacheParserUnit {
    #[must_use]
    pub const fn new(config: CacheParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
