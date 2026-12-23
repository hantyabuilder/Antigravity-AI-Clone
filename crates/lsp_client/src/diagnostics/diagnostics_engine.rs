//! Module `lsp_client::diagnostics::diagnostics_engine`.
//!
//! Domain responsibility: enriched LSP diagnostics hub tracking versioned
//! `publishDiagnostics` deltas, compiler error suppression/filtering, deterministic
//! sorting for the Problems panel, and structured agent repair summaries.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use tracing::debug;

use super::diagnostics_store::{DiagnosticCounts, DiagnosticSeverity, DiagnosticsStore, StoredDiagnostic};
use super::diagnostics_types::{
    DiagnosticBatchDelta, DiagnosticFilter, DiagnosticSortOrder, EnrichedDiagnostic,
};

/// Stateful diagnostics engine augmenting [`DiagnosticsStore`] with tags, deltas, and sorting.
#[derive(Debug, Default)]
pub struct DiagnosticsEngine {
    core: DiagnosticsStore,
    enriched_by_uri: BTreeMap<String, Vec<EnrichedDiagnostic>>,
    versions: BTreeMap<String, i64>,
    history: Vec<DiagnosticBatchDelta>,
}

impl DiagnosticsEngine {
    /// Initializes an empty enriched diagnostics engine.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Borrows the underlying raw [`DiagnosticsStore`].
    #[must_use]
    pub const fn core_store(&self) -> &DiagnosticsStore {
        &self.core
    }

    /// Applies an enriched diagnostic batch for `uri` if not stale, returning the error delta.
    pub fn publish_enriched(
        &mut self,
        uri: impl Into<String>,
        document_version: Option<i64>,
        diagnostics: Vec<EnrichedDiagnostic>,
    ) -> Option<DiagnosticBatchDelta> {
        let uri_key = uri.into();
        let stored: Vec<StoredDiagnostic> = diagnostics.iter().map(|d| d.core.clone()).collect();
        if !self.core.publish(uri_key.clone(), document_version, stored) {
            return None;
        }

        let prev_errors: HashSet<u64> = self
            .enriched_by_uri
            .get(&uri_key)
            .map(|list| {
                list.iter()
                    .filter(|d| d.is_error())
                    .map(|d| d.fingerprint)
                    .collect()
            })
            .unwrap_or_default();

        let next_errors: HashSet<u64> = diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(|d| d.fingerprint)
            .collect();

        let added_errors = next_errors.difference(&prev_errors).count();
        let resolved_errors = prev_errors.difference(&next_errors).count();
        let previous_version = self.versions.get(&uri_key).copied();
        if let Some(ver) = document_version {
            self.versions.insert(uri_key.clone(), ver);
        }

        self.enriched_by_uri.insert(uri_key.clone(), diagnostics);
        let delta = DiagnosticBatchDelta {
            uri: uri_key,
            previous_version,
            new_version: document_version,
            added_errors,
            resolved_errors,
        };
        self.history.push(delta.clone());
        debug!(
            target: "lsp_client",
            uri = %delta.uri,
            added = delta.added_errors,
            resolved = delta.resolved_errors,
            "published enriched diagnostics batch"
        );
        Some(delta)
    }

    /// Queries enriched diagnostics across all tracked URIs matching `filter` and `order`.
    #[must_use]
    pub fn query(
        &self,
        filter: &DiagnosticFilter,
        order: DiagnosticSortOrder,
    ) -> Vec<&EnrichedDiagnostic> {
        let mut results: Vec<&EnrichedDiagnostic> = self
            .enriched_by_uri
            .values()
            .flat_map(|items| items.iter())
            .filter(|d| filter.matches(d))
            .collect();

        match order {
            DiagnosticSortOrder::SeverityThenPosition => {
                results.sort_by(|a, b| {
                    a.core
                        .severity
                        .cmp(&b.core.severity)
                        .then_with(|| a.core.uri.cmp(&b.core.uri))
                        .then_with(|| a.core.range.start.cmp(&b.core.range.start))
                });
            }
            DiagnosticSortOrder::FileThenLine => {
                results.sort_by(|a, b| {
                    a.core
                        .uri
                        .cmp(&b.core.uri)
                        .then_with(|| a.core.range.start.cmp(&b.core.range.start))
                        .then_with(|| a.core.severity.cmp(&b.core.severity))
                });
            }
            DiagnosticSortOrder::FixableFirst => {
                results.sort_by(|a, b| {
                    b.has_code_action
                        .cmp(&a.has_code_action)
                        .then_with(|| a.core.severity.cmp(&b.core.severity))
                        .then_with(|| a.core.uri.cmp(&b.core.uri))
                });
            }
        }
        results
    }

    /// Counts diagnostics across all documents via [`DiagnosticsStore`].
    #[must_use]
    pub fn counts(&self) -> DiagnosticCounts {
        self.core.counts()
    }

    /// Returns recorded `publishDiagnostics` delta history.
    #[must_use]
    pub fn delta_history(&self) -> &[DiagnosticBatchDelta] {
        &self.history
    }

    /// Formats a bounded prompt summary of highest-priority errors for agent repair.
    #[must_use]
    pub fn format_repair_prompt(&self, max_items: usize) -> String {
        let filter = DiagnosticFilter {
            max_severity_rank: DiagnosticSeverity::Warning,
            exclude_unnecessary: true,
            ..DiagnosticFilter::default()
        };
        let items = self.query(&filter, DiagnosticSortOrder::FixableFirst);
        let mut out = String::new();
        for diag in items.into_iter().take(max_items) {
            let line = diag.core.range.start.line.saturating_add(1);
            let col = diag.core.range.start.character.saturating_add(1);
            let code = diag.core.code.as_deref().unwrap_or("diag");
            let fix = if diag.has_code_action { " [quickfix]" } else { "" };
            let _ = writeln!(
                out,
                "{}:{}:{}: [{:?} {}]{} {}",
                diag.core.uri, line, col, diag.core.severity, code, fix, diag.core.message
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::diagnostics_store::{LspPosition, LspRange};

    fn make_diag(uri: &str, line: u32, code: &str, fixable: bool) -> EnrichedDiagnostic {
        EnrichedDiagnostic::from_stored(
            StoredDiagnostic {
                uri: uri.to_owned(),
                range: LspRange {
                    start: LspPosition { line, character: 2 },
                    end: LspPosition { line, character: 9 },
                },
                severity: DiagnosticSeverity::Error,
                code: Some(code.to_owned()),
                source: Some("rustc".to_owned()),
                message: format!("error {code}"),
            },
            Vec::new(),
            Vec::new(),
            fixable,
        )
    }

    #[test]
    fn tracks_deltas_queries_and_formats_repair_prompt() {
        let mut engine = DiagnosticsEngine::new();
        let d1 = make_diag("file:///src/lib.rs", 10, "E0425", false);
        let d2 = make_diag("file:///src/lib.rs", 20, "E0308", true);

        let delta1 = engine.publish_enriched("file:///src/lib.rs", Some(1), vec![d1, d2]);
        assert!(delta1.is_some());
        if let Some(d) = delta1 {
            assert_eq!(d.added_errors, 2);
            assert_eq!(d.resolved_errors, 0);
        }

        // Stale older version is ignored.
        assert!(engine
            .publish_enriched("file:///src/lib.rs", Some(0), Vec::new())
            .is_none());

        let fixable = engine.query(
            &DiagnosticFilter::default(),
            DiagnosticSortOrder::FixableFirst,
        );
        assert_eq!(fixable.len(), 2);
        assert!(fixable[0].has_code_action);

        let prompt = engine.format_repair_prompt(5);
        assert!(prompt.contains("[quickfix]"));
        assert!(prompt.contains("E0308"));
    }
}
