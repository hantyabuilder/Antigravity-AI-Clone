//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceBuilderUnit {
    config: OauthPkceBuilderConfig,
    active: bool,
}

impl OauthPkceBuilderUnit {
    #[must_use]
    pub const fn new(config: OauthPkceBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
