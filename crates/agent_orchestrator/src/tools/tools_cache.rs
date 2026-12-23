//! Module agent_orchestrator::tools::tools_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToolsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToolsCacheUnit {
    config: ToolsCacheConfig,
    active: bool,
}

impl ToolsCacheUnit {
    #[must_use]
    pub const fn new(config: ToolsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
