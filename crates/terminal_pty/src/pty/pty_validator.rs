//! Module terminal_pty::pty::pty_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyValidatorUnit {
    config: PtyValidatorConfig,
    active: bool,
}

impl PtyValidatorUnit {
    #[must_use]
    pub const fn new(config: PtyValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
