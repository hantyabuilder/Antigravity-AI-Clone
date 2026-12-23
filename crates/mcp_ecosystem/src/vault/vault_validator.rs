//! Module mcp_ecosystem::vault::vault_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultValidatorUnit {
    config: VaultValidatorConfig,
    active: bool,
}

impl VaultValidatorUnit {
    #[must_use]
    pub const fn new(config: VaultValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
