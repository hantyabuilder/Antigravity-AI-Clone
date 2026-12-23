//! Module editor_core::diagnostics::next_error.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextErrorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NextErrorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NextErrorUnit {
    config: NextErrorConfig,
    active: bool,
}

impl NextErrorUnit {
    #[must_use]
    pub const fn new(config: NextErrorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
