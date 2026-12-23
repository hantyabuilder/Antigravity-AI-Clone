//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceCodecUnit {
    config: OauthPkceCodecConfig,
    active: bool,
}

impl OauthPkceCodecUnit {
    #[must_use]
    pub const fn new(config: OauthPkceCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
