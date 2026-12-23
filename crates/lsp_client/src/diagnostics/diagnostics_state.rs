//! Module `lsp_client::diagnostics::diagnostics_state`.
//!
//! Domain responsibility: aggregate workspace diagnostic tallies per document URI,
//! batch publish sequence numbers, and quick problem-panel summary snapshots.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::diagnostics::diagnostics_config::DiagnosticsConfig;
use crate::diagnostics::diagnostics_store::DiagnosticCounts;
use crate::error::Result;

/// Live workspace-wide diagnostic counters grouped by document URI.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DiagnosticsState {
    pub counts_by_uri: BTreeMap<String, DiagnosticCounts>,
    pub totals: DiagnosticCounts,
    pub publish_epoch: u64,
    pub max_diagnostics_per_file: usize,
}

impl DiagnosticsState {
    /// Initializes workspace diagnostics state validated against `config`.
    pub fn from_config(config: &DiagnosticsConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            counts_by_uri: BTreeMap::new(),
            totals: DiagnosticCounts::default(),
            publish_epoch: 0,
            max_diagnostics_per_file: config.max_diagnostics_per_file,
        })
    }

    /// Replaces diagnostic counts for `uri` and recomputes workspace totals.
    pub fn apply_uri_counts(&mut self, uri: impl Into<String>, counts: DiagnosticCounts) {
        let key = uri.into();
        if counts.errors == 0 && counts.warnings == 0 && counts.info == 0 && counts.hints == 0 {
            self.counts_by_uri.remove(&key);
        } else {
            self.counts_by_uri.insert(key, counts);
        }
        self.recompute_totals();
        self.publish_epoch = self.publish_epoch.saturating_add(1);
    }

    /// Clears all tracked diagnostics for `uri` (e.g., on file deletion).
    pub fn clear_uri(&mut self, uri: &str) {
        if self.counts_by_uri.remove(uri).is_some() {
            self.recompute_totals();
            self.publish_epoch = self.publish_epoch.saturating_add(1);
        }
    }

    fn recompute_totals(&mut self) {
        let mut next = DiagnosticCounts::default();
        for c in self.counts_by_uri.values() {
            next.errors = next.errors.saturating_add(c.errors);
            next.warnings = next.warnings.saturating_add(c.warnings);
            next.info = next.info.saturating_add(c.info);
            next.hints = next.hints.saturating_add(c.hints);
        }
        self.totals = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_and_clears_per_uri_diagnostic_totals() {
        let mut st = DiagnosticsState::from_config(&DiagnosticsConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.apply_uri_counts(
                "file:///a.rs",
                DiagnosticCounts {
                    errors: 2,
                    warnings: 1,
                    info: 0,
                    hints: 0,
                },
            );
            state.apply_uri_counts(
                "file:///b.rs",
                DiagnosticCounts {
                    errors: 1,
                    warnings: 3,
                    info: 0,
                    hints: 0,
                },
            );
            assert_eq!(state.totals.errors, 3);
            assert_eq!(state.totals.warnings, 4);
            state.clear_uri("file:///a.rs");
            assert_eq!(state.totals.errors, 1);
            assert_eq!(state.publish_epoch, 3);
        }
    }
}
