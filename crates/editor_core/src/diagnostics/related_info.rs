//! Module editor_core::diagnostics::related_info.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelatedInfoConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RelatedInfoConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RelatedInfoUnit {
    config: RelatedInfoConfig,
    active: bool,
}

impl RelatedInfoUnit {
    #[must_use]
    pub const fn new(config: RelatedInfoConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
