//! Module editor_core::gutter::click_action.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClickActionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ClickActionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ClickActionUnit {
    config: ClickActionConfig,
    active: bool,
}

impl ClickActionUnit {
    #[must_use]
    pub const fn new(config: ClickActionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
