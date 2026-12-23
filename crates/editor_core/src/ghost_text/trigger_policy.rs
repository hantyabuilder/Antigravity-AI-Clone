//! Module editor_core::ghost_text::trigger_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TriggerPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TriggerPolicyUnit {
    config: TriggerPolicyConfig,
    active: bool,
}

impl TriggerPolicyUnit {
    #[must_use]
    pub const fn new(config: TriggerPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
