//! Module editor_core::search::incremental_scan.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncrementalScanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IncrementalScanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IncrementalScanUnit {
    config: IncrementalScanConfig,
    active: bool,
}

impl IncrementalScanUnit {
    #[must_use]
    pub const fn new(config: IncrementalScanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
