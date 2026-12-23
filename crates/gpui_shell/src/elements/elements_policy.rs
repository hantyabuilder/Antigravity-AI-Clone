//! Module gpui_shell::elements::elements_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsPolicyUnit {
    config: ElementsPolicyConfig,
    active: bool,
}

impl ElementsPolicyUnit {
    #[must_use]
    pub const fn new(config: ElementsPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
