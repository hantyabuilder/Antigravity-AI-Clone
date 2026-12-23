//! Module editor_core::rope::cow_text.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CowTextConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CowTextConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CowTextUnit {
    config: CowTextConfig,
    active: bool,
}

impl CowTextUnit {
    #[must_use]
    pub const fn new(config: CowTextConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
