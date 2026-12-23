//! Module browser_subagent::qa_runner::qa_runner_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerCodecUnit {
    config: QaRunnerCodecConfig,
    active: bool,
}

impl QaRunnerCodecUnit {
    #[must_use]
    pub const fn new(config: QaRunnerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
