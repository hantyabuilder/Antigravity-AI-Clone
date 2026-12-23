//! Module gpui_shell::elements::elements_session.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsSessionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsSessionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsSessionUnit {
    config: ElementsSessionConfig,
    active: bool,
}

impl ElementsSessionUnit {
    #[must_use]
    pub const fn new(config: ElementsSessionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
