//! Module telemetry_replay::eval_harness::eval_harness_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalHarnessBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EvalHarnessBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EvalHarnessBuilderUnit {
    config: EvalHarnessBuilderConfig,
    active: bool,
}

impl EvalHarnessBuilderUnit {
    #[must_use]
    pub const fn new(config: EvalHarnessBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
