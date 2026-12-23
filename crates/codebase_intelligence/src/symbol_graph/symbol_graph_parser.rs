//! Module codebase_intelligence::symbol_graph::symbol_graph_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphParserUnit {
    config: SymbolGraphParserConfig,
    active: bool,
}

impl SymbolGraphParserUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
