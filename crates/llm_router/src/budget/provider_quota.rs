//! Module llm_router::budget::provider_quota.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderQuotaConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProviderQuotaConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProviderQuotaUnit {
    config: ProviderQuotaConfig,
    active: bool,
}

impl ProviderQuotaUnit {
    #[must_use]
    pub const fn new(config: ProviderQuotaConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
