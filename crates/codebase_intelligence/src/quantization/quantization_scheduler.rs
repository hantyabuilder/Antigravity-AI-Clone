//! Module codebase_intelligence::quantization::quantization_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationSchedulerUnit {
    config: QuantizationSchedulerConfig,
    active: bool,
}

impl QuantizationSchedulerUnit {
    #[must_use]
    pub const fn new(config: QuantizationSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
