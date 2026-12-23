//! Module browser_subagent::cdp::cdp_runtime.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpRuntimeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpRuntimeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpRuntimeUnit {
    config: CdpRuntimeConfig,
    active: bool,
}

impl CdpRuntimeUnit {
    #[must_use]
    pub const fn new(config: CdpRuntimeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
