//! Module mcp_ecosystem::host::host_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostBuilderUnit {
    config: HostBuilderConfig,
    active: bool,
}

impl HostBuilderUnit {
    #[must_use]
    pub const fn new(config: HostBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
