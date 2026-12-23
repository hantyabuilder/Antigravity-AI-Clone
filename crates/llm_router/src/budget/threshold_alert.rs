//! Module llm_router::budget::threshold_alert.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThresholdAlertConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThresholdAlertConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThresholdAlertUnit {
    config: ThresholdAlertConfig,
    active: bool,
}

impl ThresholdAlertUnit {
    #[must_use]
    pub const fn new(config: ThresholdAlertConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
