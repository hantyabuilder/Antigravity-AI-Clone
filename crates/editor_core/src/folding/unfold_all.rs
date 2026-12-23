//! Module editor_core::folding::unfold_all.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnfoldAllConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for UnfoldAllConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct UnfoldAllUnit {
    config: UnfoldAllConfig,
    active: bool,
}

impl UnfoldAllUnit {
    #[must_use]
    pub const fn new(config: UnfoldAllConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
