//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceStoreUnit {
    config: OauthPkceStoreConfig,
    active: bool,
}

impl OauthPkceStoreUnit {
    #[must_use]
    pub const fn new(config: OauthPkceStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
