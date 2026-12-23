//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkceParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkceParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkceParserUnit {
    config: OauthPkceParserConfig,
    active: bool,
}

impl OauthPkceParserUnit {
    #[must_use]
    pub const fn new(config: OauthPkceParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
