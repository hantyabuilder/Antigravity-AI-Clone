//! Module security_sandbox::bash_ast::bash_ast_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BashAstMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BashAstMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BashAstMetricsUnit {
    config: BashAstMetricsConfig,
    active: bool,
}

impl BashAstMetricsUnit {
    #[must_use]
    pub const fn new(config: BashAstMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
