//! Module editor_core::cursor::blink_timer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlinkTimerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BlinkTimerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BlinkTimerUnit {
    config: BlinkTimerConfig,
    active: bool,
}

impl BlinkTimerUnit {
    #[must_use]
    pub const fn new(config: BlinkTimerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
