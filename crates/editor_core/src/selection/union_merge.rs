//! Module editor_core::selection::union_merge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnionMergeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for UnionMergeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct UnionMergeUnit {
    config: UnionMergeConfig,
    active: bool,
}

impl UnionMergeUnit {
    #[must_use]
    pub const fn new(config: UnionMergeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
