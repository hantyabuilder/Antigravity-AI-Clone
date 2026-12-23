//! Module `lsp_client::completion::completion_config`.
//!
//! Domain responsibility: autocomplete trigger settings, resolve-on-select delays,
//! FIM ghost-text conflict arbitration, and completion item ranking bounds.

use serde::{Deserialize, Serialize};

use crate::completion::completion_types::CompletionPolicy;
use crate::error::{LspClientError, Result};

/// Runtime settings controlling LSP autocomplete popup queries and resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionConfig {
    pub policy: CompletionPolicy,
    pub resolve_timeout_ms: u64,
    pub max_cached_incomplete_items: usize,
    pub suppress_during_ghost_text_preview: bool,
}

impl Default for CompletionConfig {
    fn default() -> Self {
        Self {
            policy: CompletionPolicy::default(),
            resolve_timeout_ms: 500,
            max_cached_incomplete_items: 1_000,
            suppress_during_ghost_text_preview: false,
        }
    }
}

impl CompletionConfig {
    /// Validates visible item limits, resolve timeout, and incomplete-list cache caps.
    pub fn validate(&self) -> Result<()> {
        if self.policy.max_visible_items == 0
            || self.resolve_timeout_ms == 0
            || self.max_cached_incomplete_items == 0
        {
            return Err(LspClientError::InvalidState(
                "completion visible limit, resolve timeout, and cache size must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_completion_config_bounds() -> Result<()> {
        CompletionConfig::default().validate()?;
        let zero = CompletionConfig {
            resolve_timeout_ms: 0,
            ..CompletionConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
