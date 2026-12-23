//! Module codebase_intelligence::languages::languages_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesParserUnit {
    config: LanguagesParserConfig,
    active: bool,
}

impl LanguagesParserUnit {
    #[must_use]
    pub const fn new(config: LanguagesParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
