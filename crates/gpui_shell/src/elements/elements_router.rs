//! Module gpui_shell::elements::elements_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsRouterUnit {
    config: ElementsRouterConfig,
    active: bool,
}

impl ElementsRouterUnit {
    #[must_use]
    pub const fn new(config: ElementsRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
