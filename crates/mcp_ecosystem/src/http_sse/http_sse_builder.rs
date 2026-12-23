//! Module mcp_ecosystem::http_sse::http_sse_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseBuilderUnit {
    config: HttpSseBuilderConfig,
    active: bool,
}

impl HttpSseBuilderUnit {
    #[must_use]
    pub const fn new(config: HttpSseBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
