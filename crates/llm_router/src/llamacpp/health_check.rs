//! Module llm_router::llamacpp::health_check.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthCheckConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HealthCheckConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HealthCheckUnit {
    config: HealthCheckConfig,
    active: bool,
}

impl HealthCheckUnit {
    #[must_use]
    pub const fn new(config: HealthCheckConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
