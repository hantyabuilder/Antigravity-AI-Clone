//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceStateUnit {
    config: OauthPkceStateConfig,
    active: bool,
}

impl OauthPkceStateUnit {
    #[must_use]
    pub const fn new(config: OauthPkceStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
