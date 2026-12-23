//! Module browser_subagent::cdp::cdp_emulation.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpEmulationConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpEmulationConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpEmulationUnit {
    config: CdpEmulationConfig,
    active: bool,
}

impl CdpEmulationUnit {
    #[must_use]
    pub const fn new(config: CdpEmulationConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
