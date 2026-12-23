//! Module browser_subagent::cdp::cdp_frame_tree.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpFrameTreeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpFrameTreeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpFrameTreeUnit {
    config: CdpFrameTreeConfig,
    active: bool,
}

impl CdpFrameTreeUnit {
    #[must_use]
    pub const fn new(config: CdpFrameTreeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
