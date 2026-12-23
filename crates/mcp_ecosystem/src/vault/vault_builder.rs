//! Module mcp_ecosystem::vault::vault_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultBuilderUnit {
    config: VaultBuilderConfig,
    active: bool,
}

impl VaultBuilderUnit {
    #[must_use]
    pub const fn new(config: VaultBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
