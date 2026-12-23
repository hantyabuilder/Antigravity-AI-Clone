//! Module editor_core::btree::verify.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VerifyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VerifyUnit {
    config: VerifyConfig,
    active: bool,
}

impl VerifyUnit {
    #[must_use]
    pub const fn new(config: VerifyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
