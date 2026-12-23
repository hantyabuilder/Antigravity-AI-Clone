//! Module codebase_intelligence::symbol_graph::symbol_graph_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphSnapshotUnit {
    config: SymbolGraphSnapshotConfig,
    active: bool,
}

impl SymbolGraphSnapshotUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
