//! Module agent_orchestrator::tester::tester_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterCodecUnit {
    config: TesterCodecConfig,
    active: bool,
}

impl TesterCodecUnit {
    #[must_use]
    pub const fn new(config: TesterCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
