//! Module lsp_client::navigation::navigation_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationBuilderUnit {
    config: NavigationBuilderConfig,
    active: bool,
}

impl NavigationBuilderUnit {
    #[must_use]
    pub const fn new(config: NavigationBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
