//! Module `lsp_client::diagnostics::diagnostics_config`.
//!
//! Domain responsibility: Problems panel retention caps, agent repair prompt
//! truncation budgets, pull-diagnostic polling intervals, and sort defaults.

use serde::{Deserialize, Serialize};

use crate::diagnostics::diagnostics_types::DiagnosticSortOrder;
use crate::error::{LspClientError, Result};

/// Configuration governing workspace diagnostics retention, filtering, and export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsConfig {
    pub max_diagnostics_per_file: usize,
    pub max_delta_history: usize,
    pub default_sort: DiagnosticSortOrder,
    pub hide_unnecessary_hints_in_agent_prompt: bool,
    pub max_repair_prompt_items: usize,
    pub pull_debounce_ms: u64,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            max_diagnostics_per_file: 250,
            max_delta_history: 200,
            default_sort: DiagnosticSortOrder::FixableFirst,
            hide_unnecessary_hints_in_agent_prompt: true,
            max_repair_prompt_items: 25,
            pull_debounce_ms: 150,
        }
    }
}

impl DiagnosticsConfig {
    /// Validates non-zero diagnostic retention caps, prompt counts, and debounce timers.
    pub fn validate(&self) -> Result<()> {
        if self.max_diagnostics_per_file == 0
            || self.max_delta_history == 0
            || self.max_repair_prompt_items == 0
            || self.pull_debounce_ms == 0
        {
            return Err(LspClientError::InvalidState(
                "diagnostics limits, prompt items, and pull debounce must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_diagnostics_config_caps() -> Result<()> {
        DiagnosticsConfig::default().validate()?;
        let zero = DiagnosticsConfig {
            max_repair_prompt_items: 0,
            ..DiagnosticsConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
