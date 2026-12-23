//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerStoreUnit {
    config: SchemaSanitizerStoreConfig,
    active: bool,
}

impl SchemaSanitizerStoreUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
