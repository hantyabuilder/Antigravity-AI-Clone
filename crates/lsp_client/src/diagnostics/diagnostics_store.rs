//! Real-time LSP 3.17 diagnostics store keyed by document URI.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// LSP diagnostic severity values (`1` = Error .. `4` = Hint).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// Zero-indexed line/character position matching the LSP specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LspPosition {
    pub line: u32,
    pub character: u32,
}

/// Half-open span identifying where a diagnostic applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}

/// Normalized compiler diagnostic fed directly to agent self-correction loops.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredDiagnostic {
    pub uri: String,
    pub range: LspRange,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,
    pub source: Option<String>,
    pub message: String,
}

/// Summary severity counts across all indexed documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DiagnosticCounts {
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    pub hints: usize,
}

#[derive(Debug, Clone)]
struct DocumentBucket {
    version: Option<i64>,
    items: Vec<StoredDiagnostic>,
}

/// Maintains fresh diagnostics per URI while dropping stale document-version updates.
#[derive(Debug, Default)]
pub struct DiagnosticsStore {
    by_uri: BTreeMap<String, DocumentBucket>,
}

impl DiagnosticsStore {
    /// Creates an empty diagnostics store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces diagnostics for `uri` unless a newer `document_version` is already stored.
    ///
    /// Returns `true` if the update was applied, or `false` if discarded as stale.
    pub fn publish(
        &mut self,
        uri: impl Into<String>,
        document_version: Option<i64>,
        diagnostics: Vec<StoredDiagnostic>,
    ) -> bool {
        let key = uri.into();
        if let (Some(incoming_ver), Some(existing)) = (document_version, self.by_uri.get(&key)) {
            if let Some(current_ver) = existing.version {
                if incoming_ver < current_ver {
                    return false;
                }
            }
        }
        self.by_uri.insert(
            key,
            DocumentBucket {
                version: document_version,
                items: diagnostics,
            },
        );
        true
    }

    /// Removes all diagnostics tracked for `uri` (e.g., on file close or delete).
    pub fn clear_uri(&mut self, uri: &str) {
        self.by_uri.remove(uri);
    }

    /// Returns stored diagnostics for a single document URI.
    #[must_use]
    pub fn for_uri(&self, uri: &str) -> &[StoredDiagnostic] {
        self.by_uri
            .get(uri)
            .map_or(&[], |bucket| bucket.items.as_slice())
    }

    /// Aggregates severity counts across the entire workspace.
    #[must_use]
    pub fn counts(&self) -> DiagnosticCounts {
        let mut counts = DiagnosticCounts::default();
        for bucket in self.by_uri.values() {
            for diag in &bucket.items {
                match diag.severity {
                    DiagnosticSeverity::Error => counts.errors += 1,
                    DiagnosticSeverity::Warning => counts.warnings += 1,
                    DiagnosticSeverity::Information => counts.info += 1,
                    DiagnosticSeverity::Hint => counts.hints += 1,
                }
            }
        }
        counts
    }

    /// Formats a compact summary of up to `limit` errors for LLM repair context.
    #[must_use]
    pub fn format_errors_summary(&self, limit: usize) -> String {
        let mut out = String::new();
        let mut emitted = 0usize;
        for (uri, bucket) in &self.by_uri {
            for diag in &bucket.items {
                if diag.severity != DiagnosticSeverity::Error {
                    continue;
                }
                if emitted >= limit {
                    return out;
                }
                let code = diag.code.as_deref().unwrap_or("LSP");
                let _ = writeln!(
                    out,
                    "[{code}] {uri}:{}:{} — {}",
                    diag.range.start.line + 1,
                    diag.range.start.character + 1,
                    diag.message
                );
                emitted += 1;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_diag(uri: &str, severity: DiagnosticSeverity, msg: &str) -> StoredDiagnostic {
        StoredDiagnostic {
            uri: uri.to_owned(),
            range: LspRange {
                start: LspPosition { line: 4, character: 2 },
                end: LspPosition { line: 4, character: 8 },
            },
            severity,
            code: Some("E0425".to_owned()),
            source: Some("rust-analyzer".to_owned()),
            message: msg.to_owned(),
        }
    }

    #[test]
    fn guards_against_stale_versions_and_counts_severities() {
        let mut store = DiagnosticsStore::new();
        assert!(store.publish(
            "file:///lib.rs",
            Some(5),
            vec![sample_diag("file:///lib.rs", DiagnosticSeverity::Error, "cannot find value")],
        ));
        assert!(!store.publish("file:///lib.rs", Some(4), Vec::new()));
        assert_eq!(store.counts().errors, 1);
        assert!(store.format_errors_summary(5).contains("E0425"));
    }
}
