//! Module terminal_pty::pty::pty_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyRegistryUnit {
    config: PtyRegistryConfig,
    active: bool,
}

impl PtyRegistryUnit {
    #[must_use]
    pub const fn new(config: PtyRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
