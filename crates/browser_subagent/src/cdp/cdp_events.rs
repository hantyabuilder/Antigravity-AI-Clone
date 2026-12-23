//! Module browser_subagent::cdp::cdp_events.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpEventsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpEventsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpEventsUnit {
    config: CdpEventsConfig,
    active: bool,
}

impl CdpEventsUnit {
    #[must_use]
    pub const fn new(config: CdpEventsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
