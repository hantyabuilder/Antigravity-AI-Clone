//! Module editor_core::syntax::highlight_iter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightIterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HighlightIterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HighlightIterUnit {
    config: HighlightIterConfig,
    active: bool,
}

impl HighlightIterUnit {
    #[must_use]
    pub const fn new(config: HighlightIterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
