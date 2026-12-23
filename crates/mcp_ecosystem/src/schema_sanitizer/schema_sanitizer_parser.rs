//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerParserUnit {
    config: SchemaSanitizerParserConfig,
    active: bool,
}

impl SchemaSanitizerParserUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
