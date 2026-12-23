//! Module terminal_pty::osc133::osc133_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133BuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133BuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133BuilderUnit {
    config: Osc133BuilderConfig,
    active: bool,
}

impl Osc133BuilderUnit {
    #[must_use]
    pub const fn new(config: Osc133BuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
