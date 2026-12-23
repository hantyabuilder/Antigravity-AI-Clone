//! Module editor_core::treesitter::cancellation.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancellationConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CancellationConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CancellationUnit {
    config: CancellationConfig,
    active: bool,
}

impl CancellationUnit {
    #[must_use]
    pub const fn new(config: CancellationConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
