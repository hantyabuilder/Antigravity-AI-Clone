//! Module editor_core::syntax::syntax_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SyntaxMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SyntaxMetricsUnit {
    config: SyntaxMetricsConfig,
    active: bool,
}

impl SyntaxMetricsUnit {
    #[must_use]
    pub const fn new(config: SyntaxMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
