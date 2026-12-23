//! Module codebase_intelligence::quantization::quantization_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationRouterUnit {
    config: QuantizationRouterConfig,
    active: bool,
}

impl QuantizationRouterUnit {
    #[must_use]
    pub const fn new(config: QuantizationRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
