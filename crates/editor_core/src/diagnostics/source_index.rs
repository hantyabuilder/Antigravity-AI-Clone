//! Module editor_core::diagnostics::source_index.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceIndexConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SourceIndexConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SourceIndexUnit {
    config: SourceIndexConfig,
    active: bool,
}

impl SourceIndexUnit {
    #[must_use]
    pub const fn new(config: SourceIndexConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
