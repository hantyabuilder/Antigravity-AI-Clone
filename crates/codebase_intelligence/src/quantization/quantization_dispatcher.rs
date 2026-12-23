//! Module codebase_intelligence::quantization::quantization_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationDispatcherUnit {
    config: QuantizationDispatcherConfig,
    active: bool,
}

impl QuantizationDispatcherUnit {
    #[must_use]
    pub const fn new(config: QuantizationDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
