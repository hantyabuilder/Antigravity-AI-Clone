//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerRegistryUnit {
    config: SchemaSanitizerRegistryConfig,
    active: bool,
}

impl SchemaSanitizerRegistryUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
