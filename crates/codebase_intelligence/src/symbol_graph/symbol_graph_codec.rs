//! Module codebase_intelligence::symbol_graph::symbol_graph_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphCodecUnit {
    config: SymbolGraphCodecConfig,
    active: bool,
}

impl SymbolGraphCodecUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
