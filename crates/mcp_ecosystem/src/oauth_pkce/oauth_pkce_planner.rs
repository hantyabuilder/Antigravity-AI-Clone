//! Module mcp_ecosystem::oauth_pkce::oauth_pkce_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OauthPkcePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OauthPkcePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OauthPkcePlannerUnit {
    config: OauthPkcePlannerConfig,
    active: bool,
}

impl OauthPkcePlannerUnit {
    #[must_use]
    pub const fn new(config: OauthPkcePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
