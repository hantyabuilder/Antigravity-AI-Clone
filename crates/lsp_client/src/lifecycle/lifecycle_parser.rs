//! Module lsp_client::lifecycle::lifecycle_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleParserUnit {
    config: LifecycleParserConfig,
    active: bool,
}

impl LifecycleParserUnit {
    #[must_use]
    pub const fn new(config: LifecycleParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
