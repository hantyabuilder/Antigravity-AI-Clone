//! Module terminal_pty::multiplexer::multiplexer_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerSchedulerUnit {
    config: MultiplexerSchedulerConfig,
    active: bool,
}

impl MultiplexerSchedulerUnit {
    #[must_use]
    pub const fn new(config: MultiplexerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
