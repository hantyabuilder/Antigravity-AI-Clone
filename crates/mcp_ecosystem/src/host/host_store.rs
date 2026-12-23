//! Module mcp_ecosystem::host::host_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostStoreUnit {
    config: HostStoreConfig,
    active: bool,
}

impl HostStoreUnit {
    #[must_use]
    pub const fn new(config: HostStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
