//! Module browser_subagent::cdp::cdp_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpMetricsUnit {
    config: CdpMetricsConfig,
    active: bool,
}

impl CdpMetricsUnit {
    #[must_use]
    pub const fn new(config: CdpMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
