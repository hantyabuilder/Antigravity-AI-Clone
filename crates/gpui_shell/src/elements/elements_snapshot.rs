//! Module gpui_shell::elements::elements_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsSnapshotUnit {
    config: ElementsSnapshotConfig,
    active: bool,
}

impl ElementsSnapshotUnit {
    #[must_use]
    pub const fn new(config: ElementsSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
