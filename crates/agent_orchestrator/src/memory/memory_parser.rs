//! Module agent_orchestrator::memory::memory_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryParserUnit {
    config: MemoryParserConfig,
    active: bool,
}

impl MemoryParserUnit {
    #[must_use]
    pub const fn new(config: MemoryParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
