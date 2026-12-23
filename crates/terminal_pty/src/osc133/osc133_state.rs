//! Module terminal_pty::osc133::osc133_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133StateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133StateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133StateUnit {
    config: Osc133StateConfig,
    active: bool,
}

impl Osc133StateUnit {
    #[must_use]
    pub const fn new(config: Osc133StateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
