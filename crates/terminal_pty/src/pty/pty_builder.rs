//! Module terminal_pty::pty::pty_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyBuilderUnit {
    config: PtyBuilderConfig,
    active: bool,
}

impl PtyBuilderUnit {
    #[must_use]
    pub const fn new(config: PtyBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
