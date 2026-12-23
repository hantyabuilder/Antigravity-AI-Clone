//! Module terminal_pty::multiplexer::multiplexer_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerPlannerUnit {
    config: MultiplexerPlannerConfig,
    active: bool,
}

impl MultiplexerPlannerUnit {
    #[must_use]
    pub const fn new(config: MultiplexerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
