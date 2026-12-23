//! Module browser_subagent::cdp::cdp_cookies.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpCookiesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpCookiesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpCookiesUnit {
    config: CdpCookiesConfig,
    active: bool,
}

impl CdpCookiesUnit {
    #[must_use]
    pub const fn new(config: CdpCookiesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
