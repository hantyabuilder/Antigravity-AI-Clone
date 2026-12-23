//! Module editor_core::diagnostics::squiggle_span.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SquiggleSpanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SquiggleSpanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SquiggleSpanUnit {
    config: SquiggleSpanConfig,
    active: bool,
}

impl SquiggleSpanUnit {
    #[must_use]
    pub const fn new(config: SquiggleSpanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
