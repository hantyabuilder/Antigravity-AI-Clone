//! Module llm_router::budget::session_totals.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTotalsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SessionTotalsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SessionTotalsUnit {
    config: SessionTotalsConfig,
    active: bool,
}

impl SessionTotalsUnit {
    #[must_use]
    pub const fn new(config: SessionTotalsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
