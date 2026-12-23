//! Module editor_core::search::chunk_scanner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkScannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChunkScannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChunkScannerUnit {
    config: ChunkScannerConfig,
    active: bool,
}

impl ChunkScannerUnit {
    #[must_use]
    pub const fn new(config: ChunkScannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
