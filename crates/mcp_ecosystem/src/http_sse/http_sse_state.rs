//! Module mcp_ecosystem::http_sse::http_sse_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseStateUnit {
    config: HttpSseStateConfig,
    active: bool,
}

impl HttpSseStateUnit {
    #[must_use]
    pub const fn new(config: HttpSseStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
