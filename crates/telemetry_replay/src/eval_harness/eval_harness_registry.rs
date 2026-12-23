//! Module telemetry_replay::eval_harness::eval_harness_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalHarnessRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EvalHarnessRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EvalHarnessRegistryUnit {
    config: EvalHarnessRegistryConfig,
    active: bool,
}

impl EvalHarnessRegistryUnit {
    #[must_use]
    pub const fn new(config: EvalHarnessRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
