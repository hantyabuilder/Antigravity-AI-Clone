//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerConfigUnit {
    config: SchemaSanitizerConfigConfig,
    active: bool,
}

impl SchemaSanitizerConfigUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
