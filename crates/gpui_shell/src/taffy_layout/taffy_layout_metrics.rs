//! Module gpui_shell::taffy_layout::taffy_layout_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutMetricsUnit {
    config: TaffyLayoutMetricsConfig,
    active: bool,
}

impl TaffyLayoutMetricsUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
