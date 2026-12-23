//! Module llm_router::anthropic::rate_limit.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RateLimitUnit {
    config: RateLimitConfig,
    active: bool,
}

impl RateLimitUnit {
    #[must_use]
    pub const fn new(config: RateLimitConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
