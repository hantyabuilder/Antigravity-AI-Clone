//! Module codebase_intelligence::symbol_graph::symbol_graph_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphWatcherUnit {
    config: SymbolGraphWatcherConfig,
    active: bool,
}

impl SymbolGraphWatcherUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
