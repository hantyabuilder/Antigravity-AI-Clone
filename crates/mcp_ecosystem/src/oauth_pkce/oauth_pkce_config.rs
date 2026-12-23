//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceConfigUnit {
    config: OauthPkceConfigConfig,
    active: bool,
}

impl OauthPkceConfigUnit {
    #[must_use]
    pub const fn new(config: OauthPkceConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
