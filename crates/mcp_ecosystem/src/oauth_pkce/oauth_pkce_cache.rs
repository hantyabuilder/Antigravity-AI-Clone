//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceCacheUnit {
    config: OauthPkceCacheConfig,
    active: bool,
}

impl OauthPkceCacheUnit {
    #[must_use]
    pub const fn new(config: OauthPkceCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
