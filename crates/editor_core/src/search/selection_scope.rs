//! Module editor_core::search::selection_scope.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionScopeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelectionScopeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelectionScopeUnit {
    config: SelectionScopeConfig,
    active: bool,
}

impl SelectionScopeUnit {
    #[must_use]
    pub const fn new(config: SelectionScopeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
