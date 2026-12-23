//! Module mcp_ecosystem::http_sse::http_sse_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSsePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSsePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSsePlannerUnit {
    config: HttpSsePlannerConfig,
    active: bool,
}

impl HttpSsePlannerUnit {
    #[must_use]
    pub const fn new(config: HttpSsePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
