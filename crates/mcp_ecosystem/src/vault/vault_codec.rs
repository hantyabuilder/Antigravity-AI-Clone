//! Module mcp_ecosystem::vault::vault_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultCodecUnit {
    config: VaultCodecConfig,
    active: bool,
}

impl VaultCodecUnit {
    #[must_use]
    pub const fn new(config: VaultCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
