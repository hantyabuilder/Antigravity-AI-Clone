//! Module editor_core::layout_map::fold_map_link.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldMapLinkConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FoldMapLinkConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FoldMapLinkUnit {
    config: FoldMapLinkConfig,
    active: bool,
}

impl FoldMapLinkUnit {
    #[must_use]
    pub const fn new(config: FoldMapLinkConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
