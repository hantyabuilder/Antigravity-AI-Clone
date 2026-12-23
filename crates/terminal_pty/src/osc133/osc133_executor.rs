//! Module terminal_pty::osc133::osc133_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133ExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133ExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133ExecutorUnit {
    config: Osc133ExecutorConfig,
    active: bool,
}

impl Osc133ExecutorUnit {
    #[must_use]
    pub const fn new(config: Osc133ExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
