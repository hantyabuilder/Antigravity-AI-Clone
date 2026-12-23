//! Module browser_subagent::cdp::cdp_transport.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpTransportConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpTransportConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpTransportUnit {
    config: CdpTransportConfig,
    active: bool,
}

impl CdpTransportUnit {
    #[must_use]
    pub const fn new(config: CdpTransportConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
