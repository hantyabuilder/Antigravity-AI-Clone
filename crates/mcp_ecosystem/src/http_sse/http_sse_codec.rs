//! Module mcp_ecosystem::http_sse::http_sse_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseCodecUnit {
    config: HttpSseCodecConfig,
    active: bool,
}

impl HttpSseCodecUnit {
    #[must_use]
    pub const fn new(config: HttpSseCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
