//! Module codebase_intelligence::symbol_graph::symbol_graph_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphSchedulerUnit {
    config: SymbolGraphSchedulerConfig,
    active: bool,
}

impl SymbolGraphSchedulerUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
