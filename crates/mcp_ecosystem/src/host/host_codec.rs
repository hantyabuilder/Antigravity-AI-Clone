//! Module mcp_ecosystem::host::host_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostCodecUnit {
    config: HostCodecConfig,
    active: bool,
}

impl HostCodecUnit {
    #[must_use]
    pub const fn new(config: HostCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
