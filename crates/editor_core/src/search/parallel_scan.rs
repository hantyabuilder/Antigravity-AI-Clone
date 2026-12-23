//! Module editor_core::search::parallel_scan.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParallelScanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ParallelScanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ParallelScanUnit {
    config: ParallelScanConfig,
    active: bool,
}

impl ParallelScanUnit {
    #[must_use]
    pub const fn new(config: ParallelScanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
