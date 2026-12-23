//! Module browser_subagent::cdp::cdp_screencast.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpScreencastConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpScreencastConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpScreencastUnit {
    config: CdpScreencastConfig,
    active: bool,
}

impl CdpScreencastUnit {
    #[must_use]
    pub const fn new(config: CdpScreencastConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
