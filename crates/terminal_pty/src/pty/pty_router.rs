//! Module terminal_pty::pty::pty_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyRouterUnit {
    config: PtyRouterConfig,
    active: bool,
}

impl PtyRouterUnit {
    #[must_use]
    pub const fn new(config: PtyRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
