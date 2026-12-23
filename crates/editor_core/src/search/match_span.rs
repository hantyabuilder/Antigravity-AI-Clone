//! Module editor_core::search::match_span.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchSpanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MatchSpanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MatchSpanUnit {
    config: MatchSpanConfig,
    active: bool,
}

impl MatchSpanUnit {
    #[must_use]
    pub const fn new(config: MatchSpanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
