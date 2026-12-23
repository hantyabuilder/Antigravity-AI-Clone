//! Module editor_core::history::branch_tree.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchTreeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BranchTreeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BranchTreeUnit {
    config: BranchTreeConfig,
    active: bool,
}

impl BranchTreeUnit {
    #[must_use]
    pub const fn new(config: BranchTreeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
