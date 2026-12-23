//! Module codebase_intelligence::languages::languages_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesCodecUnit {
    config: LanguagesCodecConfig,
    active: bool,
}

impl LanguagesCodecUnit {
    #[must_use]
    pub const fn new(config: LanguagesCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
