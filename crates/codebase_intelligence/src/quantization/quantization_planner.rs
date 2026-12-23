//! Module codebase_intelligence::quantization::quantization_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationPlannerUnit {
    config: QuantizationPlannerConfig,
    active: bool,
}

impl QuantizationPlannerUnit {
    #[must_use]
    pub const fn new(config: QuantizationPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
