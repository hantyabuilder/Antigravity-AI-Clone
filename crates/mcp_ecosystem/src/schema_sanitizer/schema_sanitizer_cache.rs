//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerCacheUnit {
    config: SchemaSanitizerCacheConfig,
    active: bool,
}

impl SchemaSanitizerCacheUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
