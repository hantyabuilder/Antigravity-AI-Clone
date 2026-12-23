//! Module agent_orchestrator::self_correction::self_correction_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionParserUnit {
    config: SelfCorrectionParserConfig,
    active: bool,
}

impl SelfCorrectionParserUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
