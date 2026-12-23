//! Module mcp_ecosystem::http_sse::http_sse_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseParserUnit {
    config: HttpSseParserConfig,
    active: bool,
}

impl HttpSseParserUnit {
    #[must_use]
    pub const fn new(config: HttpSseParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
