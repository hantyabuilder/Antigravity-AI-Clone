//! Module browser_subagent::cdp::cdp_network.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpNetworkConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpNetworkConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpNetworkUnit {
    config: CdpNetworkConfig,
    active: bool,
}

impl CdpNetworkUnit {
    #[must_use]
    pub const fn new(config: CdpNetworkConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
