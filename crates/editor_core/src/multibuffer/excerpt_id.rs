//! Module editor_core::multibuffer::excerpt_id.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptIdConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExcerptIdConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExcerptIdUnit {
    config: ExcerptIdConfig,
    active: bool,
}

impl ExcerptIdUnit {
    #[must_use]
    pub const fn new(config: ExcerptIdConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
