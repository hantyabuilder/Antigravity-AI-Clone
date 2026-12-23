//! Module editor_core::treesitter::text_provider.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextProviderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TextProviderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TextProviderUnit {
    config: TextProviderConfig,
    active: bool,
}

impl TextProviderUnit {
    #[must_use]
    pub const fn new(config: TextProviderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
