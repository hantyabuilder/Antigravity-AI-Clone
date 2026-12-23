//! Module gpui_shell::taffy_layout::taffy_layout_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutPolicyUnit {
    config: TaffyLayoutPolicyConfig,
    active: bool,
}

impl TaffyLayoutPolicyUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
