//! Module terminal_pty::osc133::osc133_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133StoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133StoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133StoreUnit {
    config: Osc133StoreConfig,
    active: bool,
}

impl Osc133StoreUnit {
    #[must_use]
    pub const fn new(config: Osc133StoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
