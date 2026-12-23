//! Module editor_core::encoding::encoding_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodingPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EncodingPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EncodingPolicyUnit {
    config: EncodingPolicyConfig,
    active: bool,
}

impl EncodingPolicyUnit {
    #[must_use]
    pub const fn new(config: EncodingPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
