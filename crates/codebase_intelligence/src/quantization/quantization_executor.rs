//! Module codebase_intelligence::quantization::quantization_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationExecutorUnit {
    config: QuantizationExecutorConfig,
    active: bool,
}

impl QuantizationExecutorUnit {
    #[must_use]
    pub const fn new(config: QuantizationExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
