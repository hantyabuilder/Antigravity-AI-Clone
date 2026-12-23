//! Module `codebase_intelligence::bm25::bm25_types`.
//!
//! Domain responsibility: lexical index statistics, per-term posting diagnostics,
//! query-expansion specs, and code-tokenization profiles for [`crate::bm25`].

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Tokenization profile tuned for source code vs documentation files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Bm25TokenizerProfile {
    /// Splits camelCase, PascalCase, snake_case, and path separators.
    #[default]
    CodeIdentifiers,
    /// Lowercases whitespace/punctuation-delimited prose tokens only.
    ProseOnly,
}

/// Optional term-filter bounds attached to a lexical BM25 query.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Bm25QueryFilter {
    pub path_prefixes: Vec<String>,
    pub allowed_extensions: Vec<String>,
    pub exclude_tests: bool,
    pub max_results: usize,
}

impl Bm25QueryFilter {
    /// Checks whether a candidate `doc_id` passes prefix, extension, and test-exclusion filters.
    #[must_use]
    pub fn matches_doc(&self, doc_id: &str) -> bool {
        if self.exclude_tests
            && (doc_id.contains("/tests/")
                || doc_id.ends_with("_test.rs")
                || doc_id.ends_with(".test.ts")
                || doc_id.ends_with(".spec.ts"))
        {
            return false;
        }
        if !self.path_prefixes.is_empty()
            && !self
                .path_prefixes
                .iter()
                .any(|prefix| doc_id.starts_with(prefix))
        {
            return false;
        }
        if !self.allowed_extensions.is_empty() {
            let matches_ext = self.allowed_extensions.iter().any(|ext| {
                let clean = ext.trim_start_matches('.');
                doc_id.ends_with(&format!(".{clean}"))
            });
            if !matches_ext {
                return false;
            }
        }
        true
    }
}

/// Aggregate health and size snapshot for an active BM25 index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bm25IndexStats {
    pub document_count: usize,
    pub vocabulary_size: usize,
    pub total_tokens: usize,
    pub avg_doc_len: f64,
}

impl Bm25IndexStats {
    /// Validates basic arithmetic consistency of reported stats.
    pub fn validate(&self) -> Result<()> {
        if !self.avg_doc_len.is_finite() || self.avg_doc_len < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 avg_doc_len must be finite and non-negative".to_owned(),
            ));
        }
        if self.document_count == 0 && self.total_tokens > 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 total_tokens must be zero when document_count is zero".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_paths_extensions_and_validates_stats() -> Result<()> {
        let filter = Bm25QueryFilter {
            path_prefixes: vec!["crates/".to_owned()],
            allowed_extensions: vec!["rs".to_owned()],
            exclude_tests: true,
            max_results: 20,
        };
        assert!(filter.matches_doc("crates/editor_core/src/lib.rs"));
        assert!(!filter.matches_doc("crates/editor_core/tests/smoke_test.rs"));
        assert!(!filter.matches_doc("src/App.tsx"));

        let stats = Bm25IndexStats {
            document_count: 10,
            vocabulary_size: 400,
            total_tokens: 1200,
            avg_doc_len: 120.0,
        };
        stats.validate()?;
        Ok(())
    }
}
