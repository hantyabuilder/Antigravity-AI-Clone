//! Module lsp_client::navigation::navigation_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationConfigUnit {
    config: NavigationConfigConfig,
    active: bool,
}

impl NavigationConfigUnit {
    #[must_use]
    pub const fn new(config: NavigationConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
