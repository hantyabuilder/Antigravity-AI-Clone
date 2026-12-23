//! Tree-to-tree and working-copy diff engine with `rayon` file parallelism and unified formatting.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GitVcsEngineError, Result};

/// Status assigned to a file path when comparing two repository snapshots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileChangeStatus {
    Added,
    Deleted,
    Modified,
}

/// Classification of an individual line inside a [`FileDiffEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

/// Single line record produced while diffing two versions of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub content: String,
}

/// Per-file diff outcome with insertion/deletion counters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiffEntry {
    pub path: String,
    pub status: FileChangeStatus,
    pub insertions: usize,
    pub deletions: usize,
    pub lines: Vec<DiffLine>,
}

impl FileDiffEntry {
    /// Formats this file entry as a unified diff block suitable for patch inspection.
    #[must_use]
    pub fn format_unified(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "--- a/{}", self.path);
        let _ = writeln!(out, "+++ b/{}", self.path);
        for line in &self.lines {
            let prefix = match line.kind {
                DiffLineKind::Context => ' ',
                DiffLineKind::Added => '+',
                DiffLineKind::Removed => '-',
            };
            let _ = writeln!(out, "{prefix}{}", line.content);
        }
        out
    }
}

/// Aggregate summary returned by [`DiffEngine::diff_trees`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeDiffSummary {
    pub files_changed: usize,
    pub total_insertions: usize,
    pub total_deletions: usize,
    pub entries: Vec<FileDiffEntry>,
}

/// Computes deterministic parallel diffs across file-tree maps.
#[derive(Debug, Clone)]
pub struct DiffEngine {
    /// Maximum line-product threshold before falling back to fast prefix/suffix diffing.
    max_lcs_cells: usize,
}

impl Default for DiffEngine {
    fn default() -> Self {
        Self {
            max_lcs_cells: 250_000,
        }
    }
}

impl DiffEngine {
    /// Validates cell budget limits and constructs a new [`DiffEngine`].
    pub fn new(max_lcs_cells: usize) -> Result<Self> {
        if max_lcs_cells == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "max_lcs_cells must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { max_lcs_cells })
    }

    /// Compares two path-to-content tree snapshots in parallel using `rayon`.
    #[must_use]
    pub fn diff_trees(
        &self,
        old_tree: &BTreeMap<String, String>,
        new_tree: &BTreeMap<String, String>,
    ) -> TreeDiffSummary {
        let all_paths: Vec<&String> = old_tree
            .keys()
            .chain(new_tree.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        let entries: Vec<FileDiffEntry> = all_paths
            .par_iter()
            .filter_map(|path| {
                let old_opt = old_tree.get(*path).map(String::as_str);
                let new_opt = new_tree.get(*path).map(String::as_str);
                match (old_opt, new_opt) {
                    (Some(a), Some(b)) if a == b => None,
                    (None, Some(b)) => Some(self.build_entry(path, FileChangeStatus::Added, "", b)),
                    (Some(a), None) => Some(self.build_entry(path, FileChangeStatus::Deleted, a, "")),
                    (Some(a), Some(b)) => {
                        Some(self.build_entry(path, FileChangeStatus::Modified, a, b))
                    }
                    (None, None) => None,
                }
            })
            .collect();

        let total_insertions = entries.iter().map(|e| e.insertions).sum();
        let total_deletions = entries.iter().map(|e| e.deletions).sum();
        let files_changed = entries.len();

        debug!(
            target: "git_vcs_engine",
            files_changed,
            total_insertions,
            total_deletions,
            "computed parallel tree diff"
        );
        TreeDiffSummary {
            files_changed,
            total_insertions,
            total_deletions,
            entries,
        }
    }

    fn build_entry(
        &self,
        path: &str,
        status: FileChangeStatus,
        old_text: &str,
        new_text: &str,
    ) -> FileDiffEntry {
        let old_lines: Vec<&str> = if old_text.is_empty() {
            Vec::new()
        } else {
            old_text.lines().collect()
        };
        let new_lines: Vec<&str> = if new_text.is_empty() {
            Vec::new()
        } else {
            new_text.lines().collect()
        };

        let lines = self.diff_lines(&old_lines, &new_lines);
        let insertions = lines.iter().filter(|l| l.kind == DiffLineKind::Added).count();
        let deletions = lines.iter().filter(|l| l.kind == DiffLineKind::Removed).count();

        FileDiffEntry {
            path: path.to_owned(),
            status,
            insertions,
            deletions,
            lines,
        }
    }

    fn diff_lines(&self, old_lines: &[&str], new_lines: &[&str]) -> Vec<DiffLine> {
        let m = old_lines.len();
        let n = new_lines.len();
        if m.saturating_mul(n) > self.max_lcs_cells {
            return prefix_suffix_diff(old_lines, new_lines);
        }

        let cols = n + 1;
        let mut dp = vec![0usize; (m + 1) * cols];
        for i in (0..m).rev() {
            for j in (0..n).rev() {
                dp[i * cols + j] = if old_lines[i] == new_lines[j] {
                    dp[(i + 1) * cols + (j + 1)] + 1
                } else {
                    dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
                };
            }
        }

        let mut out = Vec::with_capacity(m.max(n));
        let mut i = 0usize;
        let mut j = 0usize;
        while i < m && j < n {
            if old_lines[i] == new_lines[j] {
                out.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(i + 1),
                    new_line: Some(j + 1),
                    content: old_lines[i].to_owned(),
                });
                i += 1;
                j += 1;
            } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
                out.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(i + 1),
                    new_line: None,
                    content: old_lines[i].to_owned(),
                });
                i += 1;
            } else {
                out.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(j + 1),
                    content: new_lines[j].to_owned(),
                });
                j += 1;
            }
        }
        while i < m {
            out.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(i + 1),
                new_line: None,
                content: old_lines[i].to_owned(),
            });
            i += 1;
        }
        while j < n {
            out.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(j + 1),
                content: new_lines[j].to_owned(),
            });
            j += 1;
        }
        out
    }
}

fn prefix_suffix_diff(old_lines: &[&str], new_lines: &[&str]) -> Vec<DiffLine> {
    let mut prefix = 0usize;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }

    let mut old_end = old_lines.len();
    let mut new_end = new_lines.len();
    while old_end > prefix && new_end > prefix && old_lines[old_end - 1] == new_lines[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }

    let mut out = Vec::new();
    for (idx, line) in old_lines[..prefix].iter().enumerate() {
        out.push(DiffLine {
            kind: DiffLineKind::Context,
            old_line: Some(idx + 1),
            new_line: Some(idx + 1),
            content: (*line).to_owned(),
        });
    }
    for (offset, line) in old_lines[prefix..old_end].iter().enumerate() {
        out.push(DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(prefix + offset + 1),
            new_line: None,
            content: (*line).to_owned(),
        });
    }
    for (offset, line) in new_lines[prefix..new_end].iter().enumerate() {
        out.push(DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(prefix + offset + 1),
            content: (*line).to_owned(),
        });
    }
    for offset in 0..(old_lines.len() - old_end) {
        out.push(DiffLine {
            kind: DiffLineKind::Context,
            old_line: Some(old_end + offset + 1),
            new_line: Some(new_end + offset + 1),
            content: old_lines[old_end + offset].to_owned(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_tree_diff_summary_and_unified_output() -> Result<()> {
        let mut old_tree = BTreeMap::new();
        old_tree.insert("src/a.rs".to_owned(), "fn a() {\n  1\n}\n".to_owned());
        old_tree.insert("src/gone.rs".to_owned(), "old\n".to_owned());

        let mut new_tree = BTreeMap::new();
        new_tree.insert("src/a.rs".to_owned(), "fn a() {\n  2\n}\n".to_owned());
        new_tree.insert("src/new.rs".to_owned(), "fresh\n".to_owned());

        let engine = DiffEngine::new(10_000)?;
        let summary = engine.diff_trees(&old_tree, &new_tree);
        assert_eq!(summary.files_changed, 3);
        assert_eq!(summary.total_insertions, 2);
        assert_eq!(summary.total_deletions, 2);

        let modified = summary
            .entries
            .iter()
            .find(|e| e.path == "src/a.rs")
            .ok_or_else(|| GitVcsEngineError::NotFound("src/a.rs diff missing".to_owned()))?;
        let unified = modified.format_unified();
        assert!(unified.contains("-  1"));
        assert!(unified.contains("+  2"));
        Ok(())
    }
}
