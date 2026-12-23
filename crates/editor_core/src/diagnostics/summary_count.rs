//! Module editor_core::diagnostics::summary_count.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryCountConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SummaryCountConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SummaryCountUnit {
    config: SummaryCountConfig,
    active: bool,
}

impl SummaryCountUnit {
    #[must_use]
    pub const fn new(config: SummaryCountConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
