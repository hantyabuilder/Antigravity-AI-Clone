//! Module editor_core::selection::shrink_syntax.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShrinkSyntaxConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShrinkSyntaxConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShrinkSyntaxUnit {
    config: ShrinkSyntaxConfig,
    active: bool,
}

impl ShrinkSyntaxUnit {
    #[must_use]
    pub const fn new(config: ShrinkSyntaxConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
