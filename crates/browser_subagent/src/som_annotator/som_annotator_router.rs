//! Module browser_subagent::som_annotator::som_annotator_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorRouterUnit {
    config: SomAnnotatorRouterConfig,
    active: bool,
}

impl SomAnnotatorRouterUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
