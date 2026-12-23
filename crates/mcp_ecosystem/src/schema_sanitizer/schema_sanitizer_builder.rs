//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerBuilderUnit {
    config: SchemaSanitizerBuilderConfig,
    active: bool,
}

impl SchemaSanitizerBuilderUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
