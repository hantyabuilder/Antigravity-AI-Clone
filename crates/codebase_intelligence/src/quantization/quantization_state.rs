//! Module codebase_intelligence::quantization::quantization_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationStateUnit {
    config: QuantizationStateConfig,
    active: bool,
}

impl QuantizationStateUnit {
    #[must_use]
    pub const fn new(config: QuantizationStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
