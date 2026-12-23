//! Module terminal_pty::shell_integration::shell_integration_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationCacheUnit {
    config: ShellIntegrationCacheConfig,
    active: bool,
}

impl ShellIntegrationCacheUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
