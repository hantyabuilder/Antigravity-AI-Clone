//! Module terminal_pty::pty::pty_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtySchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtySchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtySchedulerUnit {
    config: PtySchedulerConfig,
    active: bool,
}

impl PtySchedulerUnit {
    #[must_use]
    pub const fn new(config: PtySchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
