//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceRegistryUnit {
    config: OauthPkceRegistryConfig,
    active: bool,
}

impl OauthPkceRegistryUnit {
    #[must_use]
    pub const fn new(config: OauthPkceRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
