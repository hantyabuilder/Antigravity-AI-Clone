//! Module editor_core::treesitter::cst_dump.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CstDumpConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CstDumpConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CstDumpUnit {
    config: CstDumpConfig,
    active: bool,
}

impl CstDumpUnit {
    #[must_use]
    pub const fn new(config: CstDumpConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
