//! Module gpui_shell::focus::focus_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusBuilderUnit {
    config: FocusBuilderConfig,
    active: bool,
}

impl FocusBuilderUnit {
    #[must_use]
    pub const fn new(config: FocusBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
