//! Module telemetry_replay::eval_harness::eval_harness_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalHarnessStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EvalHarnessStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EvalHarnessStateUnit {
    config: EvalHarnessStateConfig,
    active: bool,
}

impl EvalHarnessStateUnit {
    #[must_use]
    pub const fn new(config: EvalHarnessStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
