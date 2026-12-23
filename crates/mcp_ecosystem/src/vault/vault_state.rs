//! Module mcp_ecosystem::vault::vault_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultStateUnit {
    config: VaultStateConfig,
    active: bool,
}

impl VaultStateUnit {
    #[must_use]
    pub const fn new(config: VaultStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
