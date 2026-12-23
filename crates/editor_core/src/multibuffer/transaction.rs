//! Module editor_core::multibuffer::transaction.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransactionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransactionUnit {
    config: TransactionConfig,
    active: bool,
}

impl TransactionUnit {
    #[must_use]
    pub const fn new(config: TransactionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
