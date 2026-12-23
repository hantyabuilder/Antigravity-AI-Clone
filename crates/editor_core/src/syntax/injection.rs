//! Module editor_core::syntax::injection.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InjectionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InjectionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InjectionUnit {
    config: InjectionConfig,
    active: bool,
}

impl InjectionUnit {
    #[must_use]
    pub const fn new(config: InjectionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
