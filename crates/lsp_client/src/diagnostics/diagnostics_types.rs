//! Module `lsp_client::diagnostics::diagnostics_types`.
//!
//! Domain responsibility: LSP 3.17 diagnostic tags, related-location chains,
//! enriched diagnostic fingerprints, severity/source filtering, sort orders,
//! and versioned diagnostic deltas for compiler self-correction loops.

use serde::{Deserialize, Serialize};

use super::diagnostics_store::{DiagnosticSeverity, LspRange, StoredDiagnostic};

/// Secondary metadata tag defined by LSP 3.17 (`DiagnosticTag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LspDiagnosticTag {
    Unnecessary = 1,
    Deprecated = 2,
}

/// Secondary source location explaining a diagnostic (e.g. "first borrow occurs here").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticRelatedInfo {
    pub uri: String,
    pub range: LspRange,
    pub message: String,
}

/// Rich LSP diagnostic pairing [`StoredDiagnostic`] with tags, related spans, and fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnrichedDiagnostic {
    pub core: StoredDiagnostic,
    pub tags: Vec<LspDiagnosticTag>,
    pub related: Vec<DiagnosticRelatedInfo>,
    pub has_code_action: bool,
    pub fingerprint: u64,
}

impl EnrichedDiagnostic {
    /// Constructs an enriched diagnostic and computes a stable 64-bit FNV-1a fingerprint.
    #[must_use]
    pub fn from_stored(
        core: StoredDiagnostic,
        tags: Vec<LspDiagnosticTag>,
        related: Vec<DiagnosticRelatedInfo>,
        has_code_action: bool,
    ) -> Self {
        let fingerprint = fingerprint_diagnostic(&core);
        Self {
            core,
            tags,
            related,
            has_code_action,
            fingerprint,
        }
    }

    /// Returns `true` for compiler/type errors (`DiagnosticSeverity::Error`).
    #[must_use]
    pub fn is_error(&self) -> bool {
        self.core.severity == DiagnosticSeverity::Error
    }

    /// Returns `true` if marked `Unnecessary` (e.g., unused import/variable fade-out).
    #[must_use]
    pub fn is_unnecessary(&self) -> bool {
        self.tags.contains(&LspDiagnosticTag::Unnecessary)
    }
}

/// Query filter selecting diagnostics for the Problems panel or agent repair queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticFilter {
    /// Keeps diagnostics whose severity is at least this urgent (`<=` numeric rank).
    pub max_severity_rank: DiagnosticSeverity,
    pub sources: Vec<String>,
    pub uri_prefix: Option<String>,
    pub exclude_unnecessary: bool,
}

impl Default for DiagnosticFilter {
    fn default() -> Self {
        Self {
            max_severity_rank: DiagnosticSeverity::Hint,
            sources: Vec::new(),
            uri_prefix: None,
            exclude_unnecessary: false,
        }
    }
}

impl DiagnosticFilter {
    /// Evaluates whether `diag` passes all configured severity, source, and URI criteria.
    #[must_use]
    pub fn matches(&self, diag: &EnrichedDiagnostic) -> bool {
        if diag.core.severity > self.max_severity_rank {
            return false;
        }
        if self.exclude_unnecessary && diag.is_unnecessary() {
            return false;
        }
        if let Some(prefix) = &self.uri_prefix {
            if !diag.core.uri.starts_with(prefix.as_str()) {
                return false;
            }
        }
        if !self.sources.is_empty() {
            match &diag.core.source {
                Some(src) => {
                    if !self.sources.iter().any(|allowed| allowed == src) {
                        return false;
                    }
                }
                None => return false,
            }
        }
        true
    }
}

/// Ordering rule applied to Problems panel lists and quick-fix queues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSortOrder {
    #[default]
    SeverityThenPosition,
    FileThenLine,
    FixableFirst,
}

/// Summary of diagnostic changes across a single `textDocument/publishDiagnostics` update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticBatchDelta {
    pub uri: String,
    pub previous_version: Option<i64>,
    pub new_version: Option<i64>,
    pub added_errors: usize,
    pub resolved_errors: usize,
}

impl DiagnosticBatchDelta {
    /// Net change in error count (`added - resolved`); negative means improvement.
    #[must_use]
    pub fn net_error_delta(&self) -> isize {
        let added = isize::try_from(self.added_errors).unwrap_or(isize::MAX);
        let resolved = isize::try_from(self.resolved_errors).unwrap_or(isize::MAX);
        added.saturating_sub(resolved)
    }
}

fn fingerprint_diagnostic(diag: &StoredDiagnostic) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in diag
        .uri
        .as_bytes()
        .iter()
        .chain(diag.code.as_deref().unwrap_or("").as_bytes())
        .chain(diag.message.as_bytes())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::diagnostics_store::LspPosition;

    fn sample_diag(severity: DiagnosticSeverity, source: &str) -> EnrichedDiagnostic {
        EnrichedDiagnostic::from_stored(
            StoredDiagnostic {
                uri: "file:///src/lib.rs".to_owned(),
                range: LspRange {
                    start: LspPosition {
                        line: 10,
                        character: 4,
                    },
                    end: LspPosition {
                        line: 10,
                        character: 12,
                    },
                },
                severity,
                code: Some("E0382".to_owned()),
                source: Some(source.to_owned()),
                message: "borrow of moved value".to_owned(),
            },
            vec![],
            vec![],
            true,
        )
    }

    #[test]
    fn filters_diagnostics_by_severity_source_and_tags() {
        let err = sample_diag(DiagnosticSeverity::Error, "rustc");
        let warn = EnrichedDiagnostic::from_stored(
            StoredDiagnostic {
                severity: DiagnosticSeverity::Warning,
                ..err.core.clone()
            },
            vec![LspDiagnosticTag::Unnecessary],
            vec![],
            false,
        );

        let filter = DiagnosticFilter {
            max_severity_rank: DiagnosticSeverity::Error,
            sources: vec!["rustc".to_owned()],
            uri_prefix: Some("file:///src/".to_owned()),
            exclude_unnecessary: true,
        };
        assert!(filter.matches(&err));
        assert!(!filter.matches(&warn));
        assert_ne!(err.fingerprint, 0);

        let delta = DiagnosticBatchDelta {
            uri: "file:///src/lib.rs".to_owned(),
            previous_version: Some(1),
            new_version: Some(2),
            added_errors: 1,
            resolved_errors: 3,
        };
        assert_eq!(delta.net_error_delta(), -2);
    }
}
