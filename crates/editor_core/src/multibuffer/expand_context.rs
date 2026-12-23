//! Module editor_core::multibuffer::expand_context.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandContextConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExpandContextConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExpandContextUnit {
    config: ExpandContextConfig,
    active: bool,
}

impl ExpandContextUnit {
    #[must_use]
    pub const fn new(config: ExpandContextConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
