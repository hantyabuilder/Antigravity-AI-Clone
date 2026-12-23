//! Module `editor_core::search::query`.
//!
//! Domain responsibility: search query options, smart-case inference,
//! whole-word boundary matching, simple path glob filters, and bounded query
//! history deduplication.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Case-sensitivity mode applied during buffer and workspace search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaseMode {
    Insensitive,
    Sensitive,
    /// Case-insensitive unless the needle contains an uppercase character.
    Smart,
}

/// Validated search query configuration used by literal and regex engines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchQuery {
    pub needle: String,
    pub case_mode: CaseMode,
    pub whole_word: bool,
    pub include_globs: Vec<String>,
    pub exclude_globs: Vec<String>,
}

impl SearchQuery {
    /// Constructs a validated search query.
    pub fn new(needle: impl Into<String>) -> Result<Self> {
        let needle = needle.into();
        if needle.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "search query needle must not be empty".to_owned(),
            ));
        }
        Ok(Self {
            needle,
            case_mode: CaseMode::Smart,
            whole_word: false,
            include_globs: Vec::new(),
            exclude_globs: vec!["target/**".to_owned(), "node_modules/**".to_owned()],
        })
    }

    /// Evaluates whether matching should be case-sensitive under [`CaseMode`].
    #[must_use]
    pub fn is_case_sensitive(&self) -> bool {
        match self.case_mode {
            CaseMode::Sensitive => true,
            CaseMode::Insensitive => false,
            CaseMode::Smart => self.needle.chars().any(char::is_uppercase),
        }
    }

    /// Checks whether a candidate workspace path passes include/exclude glob filters.
    #[must_use]
    pub fn matches_path(&self, path: &str) -> bool {
        let norm = path.replace('\\', "/");
        for exc in &self.exclude_globs {
            if glob_match(exc, &norm) {
                return false;
            }
        }
        if self.include_globs.is_empty() {
            return true;
        }
        self.include_globs.iter().any(|inc| glob_match(inc, &norm))
    }

    /// Verifies word boundaries around `[start, end)` inside `line` when `whole_word` is enabled.
    #[must_use]
    pub fn respects_word_boundary(&self, line: &str, start: usize, end: usize) -> bool {
        if !self.whole_word {
            return true;
        }
        let before_ok = line[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !is_word_char(c));
        let after_ok = line[end..].chars().next().is_none_or(|c| !is_word_char(c));
        before_ok && after_ok
    }
}

/// Bounded MRU search history preserving most recent distinct queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHistory {
    entries: VecDeque<String>,
    max_entries: usize,
}

impl SearchHistory {
    /// Initializes a bounded history ring.
    pub fn new(max_entries: usize) -> Result<Self> {
        if max_entries == 0 {
            return Err(EditorCoreError::InvalidState(
                "search history max_entries must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            entries: VecDeque::new(),
            max_entries,
        })
    }

    /// Records a query at the front, removing any older duplicate entry.
    pub fn push(&mut self, query: &str) {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return;
        }
        self.entries.retain(|item| item != trimmed);
        self.entries.push_front(trimmed.to_owned());
        while self.entries.len() > self.max_entries {
            self.entries.pop_back();
        }
    }

    /// Returns history items newest-first.
    #[must_use]
    pub fn items(&self) -> Vec<&str> {
        self.entries.iter().map(String::as_str).collect()
    }
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn glob_match(pattern: &str, path: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix("/**") {
        return path == prefix
            || path.starts_with(&format!("{prefix}/"))
            || path.contains(&format!("/{prefix}/"));
    }
    if let Some(ext) = pattern.strip_prefix("*.") {
        return path.ends_with(&format!(".{ext}"));
    }
    path == pattern || path.contains(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_case_word_boundary_and_globs_work() -> Result<()> {
        let mut q = SearchQuery::new("rope")?;
        assert!(!q.is_case_sensitive());
        q.needle = "Rope".to_owned();
        assert!(q.is_case_sensitive());

        q.whole_word = true;
        assert!(q.respects_word_boundary("let Rope = 1;", 4, 8));
        assert!(!q.respects_word_boundary("let RopeBuffer = 1;", 4, 8));

        q.include_globs = vec!["*.rs".to_owned()];
        assert!(q.matches_path("crates/editor_core/src/lib.rs"));
        assert!(!q.matches_path("target/debug/lib.rs"));
        assert!(!q.matches_path("README.md"));
        Ok(())
    }

    #[test]
    fn history_deduplicates_and_bounds_size() -> Result<()> {
        let mut h = SearchHistory::new(2)?;
        h.push("alpha");
        h.push("beta");
        h.push("alpha");
        h.push("gamma");
        assert_eq!(h.items(), vec!["gamma", "alpha"]);
        Ok(())
    }
}
