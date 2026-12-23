//! Module mcp_ecosystem::schema_sanitizer::schema_sanitizer_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSanitizerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchemaSanitizerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchemaSanitizerCodecUnit {
    config: SchemaSanitizerCodecConfig,
    active: bool,
}

impl SchemaSanitizerCodecUnit {
    #[must_use]
    pub const fn new(config: SchemaSanitizerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
