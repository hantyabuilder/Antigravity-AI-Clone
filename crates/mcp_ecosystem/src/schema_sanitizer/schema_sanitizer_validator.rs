//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerValidatorUnit {
    config: SchemaSanitizerValidatorConfig,
    active: bool,
}

impl SchemaSanitizerValidatorUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
