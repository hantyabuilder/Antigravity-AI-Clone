//! Module mcp_ecosystem::http_sse::http_sse_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseValidatorUnit {
    config: HttpSseValidatorConfig,
    active: bool,
}

impl HttpSseValidatorUnit {
    #[must_use]
    pub const fn new(config: HttpSseValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
