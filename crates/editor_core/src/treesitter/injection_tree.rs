//! Module editor_core::treesitter::injection_tree.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InjectionTreeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InjectionTreeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InjectionTreeUnit {
    config: InjectionTreeConfig,
    active: bool,
}

impl InjectionTreeUnit {
    #[must_use]
    pub const fn new(config: InjectionTreeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
