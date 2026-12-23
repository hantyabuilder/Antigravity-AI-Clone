//! Module terminal_pty::pty::pty_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyDispatcherUnit {
    config: PtyDispatcherConfig,
    active: bool,
}

impl PtyDispatcherUnit {
    #[must_use]
    pub const fn new(config: PtyDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
