//! Module gpui_shell::elements::elements_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsExecutorUnit {
    config: ElementsExecutorConfig,
    active: bool,
}

impl ElementsExecutorUnit {
    #[must_use]
    pub const fn new(config: ElementsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
