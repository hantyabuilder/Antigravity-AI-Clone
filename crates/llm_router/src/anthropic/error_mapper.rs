//! Module llm_router::anthropic::error_mapper.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorMapperConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ErrorMapperConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ErrorMapperUnit {
    config: ErrorMapperConfig,
    active: bool,
}

impl ErrorMapperUnit {
    #[must_use]
    pub const fn new(config: ErrorMapperConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
