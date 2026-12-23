//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceValidatorUnit {
    config: OauthPkceValidatorConfig,
    active: bool,
}

impl OauthPkceValidatorUnit {
    #[must_use]
    pub const fn new(config: OauthPkceValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
