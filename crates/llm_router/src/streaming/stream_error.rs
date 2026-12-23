//! Module llm_router::streaming::stream_error.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamErrorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StreamErrorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StreamErrorUnit {
    config: StreamErrorConfig,
    active: bool,
}

impl StreamErrorUnit {
    #[must_use]
    pub const fn new(config: StreamErrorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
