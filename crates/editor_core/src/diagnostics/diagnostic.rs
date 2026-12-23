//! Module `editor_core::diagnostics::diagnostic`.
//!
//! Domain responsibility: rich single-diagnostic coordinate model, edit-shifting
//! span math, related-location references, and validated diagnostic builder.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Diagnostic severity level aligned with LSP 3.17 specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DiagSeverity {
    Error = 1,
    Warning = 2,
    Information = 3,
    Hint = 4,
}

/// Optional semantic tag attached to editor diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagTag {
    Unnecessary,
    Deprecated,
}

/// 0-based inclusive-start / exclusive-end line-column diagnostic span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DiagSpan {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

impl DiagSpan {
    /// Creates a span and validates ordering invariants.
    pub fn new(
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
    ) -> Result<Self> {
        let span = Self {
            start_line,
            start_col,
            end_line,
            end_col,
        };
        if !span.is_valid() {
            return Err(EditorCoreError::InvalidState(format!(
                "diagnostic span end ({end_line}:{end_col}) precedes start ({start_line}:{start_col})"
            )));
        }
        Ok(span)
    }

    /// Returns `true` when `(start_line, start_col) <= (end_line, end_col)`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (self.start_line, self.start_col) <= (self.end_line, self.end_col)
    }

    /// Returns `true` if `line` intersects this diagnostic range.
    #[must_use]
    pub fn covers_line(&self, line: usize) -> bool {
        line >= self.start_line && line <= self.end_line
    }

    /// Shifts line coordinates following an edit that replaced `old_lines` with `new_lines` at `at_line`.
    #[must_use]
    pub fn shift_lines(&self, at_line: usize, old_lines: usize, new_lines: usize) -> Self {
        let edit_end = at_line.saturating_add(old_lines);
        if self.end_line < at_line {
            return *self;
        }
        let delta_pos = new_lines.saturating_sub(old_lines);
        let delta_neg = old_lines.saturating_sub(new_lines);

        let shift_coord = |line: usize| -> usize {
            if line < at_line {
                line
            } else if line >= edit_end {
                line.saturating_add(delta_pos).saturating_sub(delta_neg)
            } else {
                at_line.saturating_add(new_lines)
            }
        };

        let start_line = shift_coord(self.start_line);
        let end_line = shift_coord(self.end_line).max(start_line);
        Self {
            start_line,
            start_col: self.start_col,
            end_line,
            end_col: self.end_col,
        }
    }
}

/// Secondary cross-file reference explaining why a diagnostic occurred.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelatedDiagInfo {
    pub file_path: String,
    pub span: DiagSpan,
    pub message: String,
}

/// Lightweight inline quick-fix suggestion embedded in diagnostic metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickFixHint {
    pub title: String,
    pub span: DiagSpan,
    pub replacement: String,
    pub is_preferred: bool,
}

/// Complete immutable diagnostic record stored by `editor_core`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticRecord {
    pub id: String,
    pub source: String,
    pub code: Option<String>,
    pub severity: DiagSeverity,
    pub span: DiagSpan,
    pub message: String,
    pub tags: Vec<DiagTag>,
    pub related: Vec<RelatedDiagInfo>,
    pub quick_fixes: Vec<QuickFixHint>,
    pub stale: bool,
}

impl DiagnosticRecord {
    /// Returns a stable deterministic 64-bit FNV-1a fingerprint ignoring transient `id`.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mix_bytes = |h: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *h ^= u64::from(b);
                *h = h.wrapping_mul(0x0100_0000_01b3);
            }
        };
        mix_bytes(&mut hash, self.source.as_bytes());
        if let Some(ref code) = self.code {
            mix_bytes(&mut hash, code.as_bytes());
        }
        mix_bytes(&mut hash, &(self.severity as u8).to_le_bytes());
        mix_bytes(&mut hash, &self.span.start_line.to_le_bytes());
        mix_bytes(&mut hash, &self.span.start_col.to_le_bytes());
        mix_bytes(&mut hash, self.message.as_bytes());
        hash
    }

    /// Formats a compiler-style single-line diagnostic summary for agents.
    #[must_use]
    pub fn format_compact(&self) -> String {
        let sev = match self.severity {
            DiagSeverity::Error => "error",
            DiagSeverity::Warning => "warning",
            DiagSeverity::Information => "info",
            DiagSeverity::Hint => "hint",
        };
        let code_part = self
            .code
            .as_deref()
            .map(|c| format!("[{c}]"))
            .unwrap_or_default();
        format!(
            "{sev}{code_part} ({}:{}-{}:{}): {}",
            self.span.start_line + 1,
            self.span.start_col + 1,
            self.span.end_line + 1,
            self.span.end_col + 1,
            self.message
        )
    }
}

/// Validated fluent builder for [`DiagnosticRecord`].
#[derive(Debug, Clone)]
pub struct DiagnosticBuilder {
    id: String,
    source: String,
    code: Option<String>,
    severity: DiagSeverity,
    span: DiagSpan,
    message: String,
    tags: Vec<DiagTag>,
    related: Vec<RelatedDiagInfo>,
    quick_fixes: Vec<QuickFixHint>,
}

impl DiagnosticBuilder {
    /// Initializes a diagnostic builder with mandatory identity, severity, span, and message.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        source: impl Into<String>,
        severity: DiagSeverity,
        span: DiagSpan,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            code: None,
            severity,
            span,
            message: message.into(),
            tags: Vec::new(),
            related: Vec::new(),
            quick_fixes: Vec::new(),
        }
    }

    /// Attaches compiler/linter diagnostic code (e.g. `E0308`).
    pub fn code(&mut self, code: impl Into<String>) -> &mut Self {
        self.code = Some(code.into());
        self
    }

    /// Attaches a semantic tag if not already present.
    pub fn push_tag(&mut self, tag: DiagTag) -> &mut Self {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
        self
    }

    /// Attaches related cross-file diagnostic context.
    pub fn push_related(&mut self, related: RelatedDiagInfo) -> &mut Self {
        self.related.push(related);
        self
    }

    /// Attaches an inline quick-fix candidate.
    pub fn push_quick_fix(&mut self, hint: QuickFixHint) -> &mut Self {
        self.quick_fixes.push(hint);
        self
    }

    /// Validates all invariants and builds [`DiagnosticRecord`].
    pub fn build(self) -> Result<DiagnosticRecord> {
        if self.id.trim().is_empty() || self.source.trim().is_empty() {
            return Err(EditorCoreError::InvalidState(
                "diagnostic id and source cannot be empty".to_owned(),
            ));
        }
        if self.message.trim().is_empty() {
            return Err(EditorCoreError::InvalidState(
                "diagnostic message cannot be empty".to_owned(),
            ));
        }
        if !self.span.is_valid() {
            return Err(EditorCoreError::InvalidState(
                "diagnostic span end precedes start".to_owned(),
            ));
        }

        debug!(
            target: "editor_core",
            id = %self.id,
            source = %self.source,
            severity = ?self.severity,
            "constructed DiagnosticRecord"
        );
        Ok(DiagnosticRecord {
            id: self.id,
            source: self.source,
            code: self.code,
            severity: self.severity,
            span: self.span,
            message: self.message,
            tags: self.tags,
            related: self.related,
            quick_fixes: self.quick_fixes,
            stale: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_formats_and_shifts_diagnostic_span() -> Result<()> {
        let span = DiagSpan::new(10, 4, 10, 12)?;
        let mut builder = DiagnosticBuilder::new(
            "d-1",
            "rust-analyzer",
            DiagSeverity::Error,
            span,
            "mismatched types",
        );
        builder.code("E0308").push_tag(DiagTag::Unnecessary);
        let record = builder.build()?;

        assert!(record.format_compact().contains("error[E0308] (11:5-11:13)"));
        let shifted = record.span.shift_lines(3, 1, 4);
        assert_eq!(shifted.start_line, 13);
        assert_eq!(shifted.end_line, 13);
        Ok(())
    }

    #[test]
    fn rejects_inverted_span_or_blank_message() {
        assert!(DiagSpan::new(5, 8, 5, 2).is_err());
        let span = DiagSpan {
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 1,
        };
        assert!(DiagnosticBuilder::new("id", "rustc", DiagSeverity::Hint, span, "  ")
            .build()
            .is_err());
    }
}
