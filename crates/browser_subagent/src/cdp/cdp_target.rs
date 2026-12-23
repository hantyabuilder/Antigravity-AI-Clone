//! Module browser_subagent::cdp::cdp_target.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpTargetConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpTargetConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpTargetUnit {
    config: CdpTargetConfig,
    active: bool,
}

impl CdpTargetUnit {
    #[must_use]
    pub const fn new(config: CdpTargetConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
