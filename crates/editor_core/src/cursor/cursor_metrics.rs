//! Module editor_core::cursor::cursor_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CursorMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CursorMetricsUnit {
    config: CursorMetricsConfig,
    active: bool,
}

impl CursorMetricsUnit {
    #[must_use]
    pub const fn new(config: CursorMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
