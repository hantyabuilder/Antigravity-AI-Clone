//! Module `git_vcs_engine::diff_engine::diff_engine_types`.
//!
//! Domain responsibility: diff algorithm configuration, whitespace policies,
//! unified `@@` hunk headers, rename similarity scoring, binary disposition,
//! and repository patch summary statistics.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

/// Line-matching algorithm selected by the Git diff engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffAlgorithmKind {
    #[default]
    Histogram,
    Myers,
    Patience,
    MinimalPrefixSuffix,
}

/// Whitespace normalization strategy during diff comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhitespacePolicy {
    #[default]
    Exact,
    IgnoreTrailing,
    IgnoreIndentationChanges,
    IgnoreAll,
}

/// Configurable bounds and matching rules for tree/index diff computation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineConfig {
    pub algorithm: DiffAlgorithmKind,
    pub whitespace: WhitespacePolicy,
    pub context_lines: usize,
    pub max_lcs_cells: usize,
    pub detect_renames: bool,
    pub rename_similarity_threshold_pct: u8,
    pub max_file_bytes: usize,
}

impl Default for DiffEngineConfig {
    fn default() -> Self {
        Self {
            algorithm: DiffAlgorithmKind::Histogram,
            whitespace: WhitespacePolicy::Exact,
            context_lines: 3,
            max_lcs_cells: 250_000,
            detect_renames: true,
            rename_similarity_threshold_pct: 55,
            max_file_bytes: 4 * 1024 * 1024,
        }
    }
}

impl DiffEngineConfig {
    /// Validates budget caps and rename threshold percentage (`1..=100`).
    pub fn validate(&self) -> Result<()> {
        if self.max_lcs_cells == 0 || self.max_file_bytes == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "diff engine cell and file byte budgets must be greater than zero".to_owned(),
            ));
        }
        if self.rename_similarity_threshold_pct == 0 || self.rename_similarity_threshold_pct > 100
        {
            return Err(GitVcsEngineError::InvalidState(
                "rename similarity threshold must be within 1..=100".to_owned(),
            ));
        }
        Ok(())
    }
}

/// POSIX/Git file mode tracked across diff headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileMode {
    #[default]
    Regular,
    Executable,
    Symlink,
    Submodule,
}

impl FileMode {
    /// Six-digit octal mode string rendered in Git extended diff headers.
    #[must_use]
    pub const fn as_octal_str(self) -> &'static str {
        match self {
            Self::Regular => "100644",
            Self::Executable => "100755",
            Self::Symlink => "120000",
            Self::Submodule => "160000",
        }
    }
}

/// Indicates whether a changed blob is diffable UTF-8 text or skipped binary data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BinaryDisposition {
    Text,
    BinarySkipped { byte_len: usize },
}

/// 1-based hunk coordinates formatted as `@@ -old,count +new,count @@`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunkRange {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub context_heading: Option<String>,
}

impl DiffHunkRange {
    /// Renders a standard unified diff hunk header line.
    #[must_use]
    pub fn format_header(&self) -> String {
        match &self.context_heading {
            Some(heading) if !heading.trim().is_empty() => format!(
                "@@ -{},{} +{},{} @@ {}",
                self.old_start, self.old_count, self.new_start, self.new_count, heading
            ),
            _ => format!(
                "@@ -{},{} +{},{} @@",
                self.old_start, self.old_count, self.new_start, self.new_count
            ),
        }
    }
}

/// Paired old/new path detected as a probable rename or move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameCandidate {
    pub old_path: String,
    pub new_path: String,
    pub similarity_pct: u8,
}

/// Computes deterministic line-set Jaccard similarity in `0..=100` for rename detection.
#[must_use]
pub fn jaccard_line_similarity(old_text: &str, new_text: &str) -> u8 {
    if old_text == new_text {
        return 100;
    }
    let old_lines: BTreeSet<&str> = old_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let new_lines: BTreeSet<&str> = new_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if old_lines.is_empty() && new_lines.is_empty() {
        return 100;
    }
    if old_lines.is_empty() || new_lines.is_empty() {
        return 0;
    }
    let intersection = old_lines.intersection(&new_lines).count();
    let union = old_lines.union(&new_lines).count();
    if union == 0 {
        return 0;
    }
    u8::try_from((intersection.saturating_mul(100)) / union).unwrap_or(100)
}

/// Aggregate repository patch metrics for UI status pills and review gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PatchStats {
    pub files_added: usize,
    pub files_modified: usize,
    pub files_deleted: usize,
    pub files_renamed: usize,
    pub binary_files: usize,
    pub total_insertions: usize,
    pub total_deletions: usize,
}

impl PatchStats {
    /// Net signed line delta (`insertions - deletions`).
    #[must_use]
    pub fn net_line_delta(&self) -> isize {
        let ins = isize::try_from(self.total_insertions).unwrap_or(isize::MAX);
        let del = isize::try_from(self.total_deletions).unwrap_or(isize::MAX);
        ins.saturating_sub(del)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_unified_hunk_headers_and_validates_config() -> Result<()> {
        DiffEngineConfig::default().validate()?;
        let hunk = DiffHunkRange {
            old_start: 14,
            old_count: 5,
            new_start: 14,
            new_count: 8,
            context_heading: Some("fn diff_trees".to_owned()),
        };
        assert_eq!(hunk.format_header(), "@@ -14,5 +14,8 @@ fn diff_trees");
        assert_eq!(FileMode::Executable.as_octal_str(), "100755");
        Ok(())
    }

    #[test]
    fn rename_similarity_and_patch_stats_behave_accurately() {
        let a = "fn alpha() {}\nfn beta() {}\nfn gamma() {}\n";
        let b = "fn alpha() {}\nfn beta() {}\nfn delta() {}\n";
        let sim = jaccard_line_similarity(a, b);
        assert_eq!(sim, 50);

        let stats = PatchStats {
            files_modified: 1,
            total_insertions: 12,
            total_deletions: 7,
            ..PatchStats::default()
        };
        assert_eq!(stats.net_line_delta(), 5);
    }
}
