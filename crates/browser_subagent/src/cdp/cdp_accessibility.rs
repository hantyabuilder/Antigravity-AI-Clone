//! Module browser_subagent::cdp::cdp_accessibility.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpAccessibilityConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpAccessibilityConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpAccessibilityUnit {
    config: CdpAccessibilityConfig,
    active: bool,
}

impl CdpAccessibilityUnit {
    #[must_use]
    pub const fn new(config: CdpAccessibilityConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
