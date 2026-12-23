//! Module mcp_ecosystem::host::host_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostExecutorUnit {
    config: HostExecutorConfig,
    active: bool,
}

impl HostExecutorUnit {
    #[must_use]
    pub const fn new(config: HostExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
