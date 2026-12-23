//! Module git_vcs_engine::history::history_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryCodecUnit {
    config: HistoryCodecConfig,
    active: bool,
}

impl HistoryCodecUnit {
    #[must_use]
    pub const fn new(config: HistoryCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
