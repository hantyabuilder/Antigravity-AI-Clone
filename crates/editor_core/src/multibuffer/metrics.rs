//! Module editor_core::multibuffer::metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MetricsUnit {
    config: MetricsConfig,
    active: bool,
}

impl MetricsUnit {
    #[must_use]
    pub const fn new(config: MetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
