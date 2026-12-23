//! Module editor_core::btree::context.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ContextUnit {
    config: ContextConfig,
    active: bool,
}

impl ContextUnit {
    #[must_use]
    pub const fn new(config: ContextConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
