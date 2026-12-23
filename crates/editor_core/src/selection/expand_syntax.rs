//! Module editor_core::selection::expand_syntax.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandSyntaxConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExpandSyntaxConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExpandSyntaxUnit {
    config: ExpandSyntaxConfig,
    active: bool,
}

impl ExpandSyntaxUnit {
    #[must_use]
    pub const fn new(config: ExpandSyntaxConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
