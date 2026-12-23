//! Module editor_core::diagnostics::inline_lens.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineLensConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InlineLensConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InlineLensUnit {
    config: InlineLensConfig,
    active: bool,
}

impl InlineLensUnit {
    #[must_use]
    pub const fn new(config: InlineLensConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
