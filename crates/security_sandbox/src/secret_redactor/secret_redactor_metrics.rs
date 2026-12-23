//! Module security_sandbox::secret_redactor::secret_redactor_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRedactorMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SecretRedactorMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SecretRedactorMetricsUnit {
    config: SecretRedactorMetricsConfig,
    active: bool,
}

impl SecretRedactorMetricsUnit {
    #[must_use]
    pub const fn new(config: SecretRedactorMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
