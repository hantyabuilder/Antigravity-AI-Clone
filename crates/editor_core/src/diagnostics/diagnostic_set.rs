//! Per-buffer diagnostic collection with deduplication, source replacement, and wrap navigation.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Ordered severity classification mapped directly from LSP 3.17 diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// Normalized editor diagnostic anchored to 0-based line/column buffer coordinates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorDiagnostic {
    pub id: String,
    pub source: String,
    pub code: Option<String>,
    pub severity: DiagnosticSeverity,
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub message: String,
}

impl EditorDiagnostic {
    /// Returns `true` when this diagnostic spans across `line`.
    #[must_use]
    pub fn covers_line(&self, line: usize) -> bool {
        line >= self.start_line && line <= self.end_line
    }

    /// Stable deduplication key ignoring generated IDs.
    #[must_use]
    fn dedup_key(&self) -> (&str, Option<&str>, usize, usize, &str) {
        (
            self.source.as_str(),
            self.code.as_deref(),
            self.start_line,
            self.start_col,
            self.message.as_str(),
        )
    }
}

/// Aggregate count per severity rendered in editor status bars and minimaps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticCounts {
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    pub hints: usize,
}

impl DiagnosticCounts {
    /// Total diagnostic entries across all severity tiers.
    #[must_use]
    pub fn total(&self) -> usize {
        self.errors
            .saturating_add(self.warnings)
            .saturating_add(self.info)
            .saturating_add(self.hints)
    }
}

/// Sorted, deduplicated collection of diagnostics scoped to a single editor buffer.
#[derive(Debug, Clone, Default)]
pub struct DiagnosticSet {
    items: Vec<EditorDiagnostic>,
}

impl DiagnosticSet {
    /// Creates an empty [`DiagnosticSet`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Atomically replaces every diagnostic owned by `source`, preserving all other sources.
    pub fn replace_source(
        &mut self,
        source: &str,
        incoming: Vec<EditorDiagnostic>,
    ) -> Result<usize> {
        if source.trim().is_empty() {
            return Err(EditorCoreError::InvalidState(
                "diagnostic source cannot be empty".to_owned(),
            ));
        }

        self.items.retain(|d| d.source != source);
        let mut inserted = 0usize;
        for diag in incoming {
            if diag.end_line < diag.start_line {
                return Err(EditorCoreError::InvalidState(format!(
                    "diagnostic '{}' end_line precedes start_line",
                    diag.id
                )));
            }
            let duplicate = self.items.iter().any(|existing| {
                existing.dedup_key() == diag.dedup_key()
            });
            if !duplicate {
                self.items.push(diag);
                inserted = inserted.saturating_add(1);
            }
        }

        self.items.sort_by_key(|d| {
            (d.start_line, d.start_col, d.severity, d.end_line, d.end_col)
        });
        debug!(
            target: "editor_core",
            source,
            inserted,
            total = self.items.len(),
            "updated buffer diagnostic set"
        );
        Ok(inserted)
    }

    /// Clears all diagnostics across all sources.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Returns all diagnostics overlapping `line`.
    #[must_use]
    pub fn on_line(&self, line: usize) -> Vec<&EditorDiagnostic> {
        self.items.iter().filter(|d| d.covers_line(line)).collect()
    }

    /// Returns the most severe diagnostic overlapping `line`, if any.
    #[must_use]
    pub fn worst_on_line(&self, line: usize) -> Option<&EditorDiagnostic> {
        self.items
            .iter()
            .filter(|d| d.covers_line(line))
            .min_by_key(|d| d.severity)
    }

    /// Finds the next diagnostic at or after `(line, col)` matching `max_severity`, wrapping around.
    #[must_use]
    pub fn next_from(
        &self,
        line: usize,
        col: usize,
        max_severity: DiagnosticSeverity,
    ) -> Option<&EditorDiagnostic> {
        let filtered: Vec<&EditorDiagnostic> = self
            .items
            .iter()
            .filter(|d| d.severity <= max_severity)
            .collect();
        if filtered.is_empty() {
            return None;
        }
        filtered
            .iter()
            .copied()
            .find(|d| (d.start_line, d.start_col) > (line, col))
            .or_else(|| filtered.first().copied())
    }

    /// Finds the previous diagnostic before `(line, col)` matching `max_severity`, wrapping around.
    #[must_use]
    pub fn prev_from(
        &self,
        line: usize,
        col: usize,
        max_severity: DiagnosticSeverity,
    ) -> Option<&EditorDiagnostic> {
        let filtered: Vec<&EditorDiagnostic> = self
            .items
            .iter()
            .filter(|d| d.severity <= max_severity)
            .collect();
        if filtered.is_empty() {
            return None;
        }
        filtered
            .iter()
            .copied()
            .rev()
            .find(|d| (d.start_line, d.start_col) < (line, col))
            .or_else(|| filtered.last().copied())
    }

    /// Computes aggregate counts broken down by severity.
    #[must_use]
    pub fn counts(&self) -> DiagnosticCounts {
        let mut out = DiagnosticCounts::default();
        for diag in &self.items {
            match diag.severity {
                DiagnosticSeverity::Error => out.errors = out.errors.saturating_add(1),
                DiagnosticSeverity::Warning => out.warnings = out.warnings.saturating_add(1),
                DiagnosticSeverity::Information => out.info = out.info.saturating_add(1),
                DiagnosticSeverity::Hint => out.hints = out.hints.saturating_add(1),
            }
        }
        out
    }

    /// Total number of retained diagnostics.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when no diagnostics are active in the buffer.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(id: &str, src: &str, sev: DiagnosticSeverity, line: usize, msg: &str) -> EditorDiagnostic {
        EditorDiagnostic {
            id: id.to_owned(),
            source: src.to_owned(),
            code: Some("E001".to_owned()),
            severity: sev,
            start_line: line,
            start_col: 0,
            end_line: line,
            end_col: 4,
            message: msg.to_owned(),
        }
    }

    #[test]
    fn deduplicates_replaces_by_source_and_wraps_navigation() -> Result<()> {
        let mut set = DiagnosticSet::new();
        set.replace_source(
            "rustc",
            vec![
                diag("1", "rustc", DiagnosticSeverity::Warning, 2, "unused var"),
                diag("1b", "rustc", DiagnosticSeverity::Warning, 2, "unused var"),
                diag("2", "rustc", DiagnosticSeverity::Error, 10, "type mismatch"),
            ],
        )?;
        assert_eq!(set.len(), 2);
        assert_eq!(set.counts().errors, 1);
        assert_eq!(set.counts().warnings, 1);
        assert_eq!(
            set.next_from(10, 5, DiagnosticSeverity::Error).map(|d| d.start_line),
            Some(10)
        );
        assert_eq!(
            set.prev_from(0, 0, DiagnosticSeverity::Warning).map(|d| d.start_line),
            Some(10)
        );

        set.replace_source("clippy", vec![diag("3", "clippy", DiagnosticSeverity::Hint, 2, "style")])?;
        assert_eq!(
            set.worst_on_line(2).map(|d| d.severity),
            Some(DiagnosticSeverity::Warning)
        );
        Ok(())
    }
}
