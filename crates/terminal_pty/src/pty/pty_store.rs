//! Module terminal_pty::pty::pty_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyStoreUnit {
    config: PtyStoreConfig,
    active: bool,
}

impl PtyStoreUnit {
    #[must_use]
    pub const fn new(config: PtyStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
