//! Module `codebase_intelligence::indexing::indexing_types`.
//!
//! Domain responsibility: workspace file-discovery rules, incremental index
//! change batches, chunking limits, and pipeline progress statistics.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Reason a workspace file entered the incremental indexing queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexChangeKind {
    Created,
    Modified,
    Deleted,
    Renamed,
}

/// Single workspace path event queued for Tree-sitter + embedding re-indexing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileIndexDelta {
    pub path: String,
    pub kind: IndexChangeKind,
    pub size_bytes: u64,
    pub content_mtime_ms: u64,
}

/// File exclusion, size cap, and chunk splitting settings for workspace indexing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingPolicy {
    pub max_file_bytes: u64,
    pub max_chunk_lines: usize,
    pub chunk_overlap_lines: usize,
    pub worker_threads: usize,
    pub respect_gitignore: bool,
    pub ignored_dirs: Vec<String>,
}

impl Default for IndexingPolicy {
    fn default() -> Self {
        Self {
            max_file_bytes: 2 * 1024 * 1024,
            max_chunk_lines: 120,
            chunk_overlap_lines: 16,
            worker_threads: 4,
            respect_gitignore: true,
            ignored_dirs: vec![
                ".git".to_owned(),
                "target".to_owned(),
                "node_modules".to_owned(),
                "dist".to_owned(),
            ],
        }
    }
}

impl IndexingPolicy {
    /// Validates non-zero caps and ensures `chunk_overlap_lines < max_chunk_lines`.
    pub fn validate(&self) -> Result<()> {
        if self.max_file_bytes == 0 || self.max_chunk_lines == 0 || self.worker_threads == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "indexing policy caps and worker_threads must be > 0".to_owned(),
            ));
        }
        if self.chunk_overlap_lines >= self.max_chunk_lines {
            return Err(CodebaseIntelligenceError::InvalidState(
                "chunk_overlap_lines must be strictly smaller than max_chunk_lines".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when `rel_path` falls outside ignored directories and within size caps.
    #[must_use]
    pub fn should_index(&self, rel_path: &str, size_bytes: u64) -> bool {
        if size_bytes > self.max_file_bytes {
            return false;
        }
        let norm = rel_path.replace('\\', "/");
        for seg in norm.split('/') {
            if self.ignored_dirs.iter().any(|ignored| ignored == seg) {
                return false;
            }
        }
        true
    }
}

/// Progress counters emitted while an indexing pass scans and chunks files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IndexingProgressStats {
    pub files_discovered: usize,
    pub files_indexed: usize,
    pub files_skipped: usize,
    pub chunks_emitted: usize,
    pub failed_files: usize,
}

impl IndexingProgressStats {
    /// Integer completion percentage `[0..=100]` relative to discovered files.
    #[must_use]
    pub fn completion_pct(&self) -> u8 {
        if self.files_discovered == 0 {
            return 100;
        }
        let done = self
            .files_indexed
            .saturating_add(self.files_skipped)
            .saturating_add(self.failed_files)
            .min(self.files_discovered);
        u8::try_from((done.saturating_mul(100)) / self.files_discovered).unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_indexing_policy_and_path_filtering() -> Result<()> {
        let policy = IndexingPolicy::default();
        policy.validate()?;
        assert!(policy.should_index("crates/editor_core/src/lib.rs", 4_096));
        assert!(!policy.should_index("target/debug/deps/foo.rlib", 1_024));
        assert!(!policy.should_index("huge.bin", 10 * 1024 * 1024));

        let bad = IndexingPolicy {
            chunk_overlap_lines: 120,
            max_chunk_lines: 120,
            ..policy
        };
        assert!(bad.validate().is_err());

        let stats = IndexingProgressStats {
            files_discovered: 10,
            files_indexed: 6,
            files_skipped: 2,
            chunks_emitted: 40,
            failed_files: 0,
        };
        assert_eq!(stats.completion_pct(), 80);
        Ok(())
    }
}
