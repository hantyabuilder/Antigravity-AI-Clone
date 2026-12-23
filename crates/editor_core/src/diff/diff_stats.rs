//! Module `editor_core::diff::diff_stats`.
//!
//! Domain responsibility: aggregating added/deleted line counts, net delta,
//! per-file patch summaries, and compact Git-style `+++---` bar histograms
//! from [`UnifiedHunk`] collections.

use serde::{Deserialize, Serialize};

use crate::diff::hunk::{HunkLineKind, UnifiedHunk};

/// Quantitative diff summary computed over one or more unified diff hunks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DiffStats {
    pub hunk_count: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub context_lines: usize,
}

impl DiffStats {
    /// Computes [`DiffStats`] directly from a slice of [`UnifiedHunk`] values.
    #[must_use]
    pub fn from_hunks(hunks: &[UnifiedHunk]) -> Self {
        let mut stats = Self {
            hunk_count: hunks.len(),
            ..Self::default()
        };
        for hunk in hunks {
            for line in &hunk.lines {
                match line.kind {
                    HunkLineKind::Insert => stats.insertions = stats.insertions.saturating_add(1),
                    HunkLineKind::Delete => stats.deletions = stats.deletions.saturating_add(1),
                    HunkLineKind::Context => {
                        stats.context_lines = stats.context_lines.saturating_add(1);
                    }
                }
            }
        }
        stats
    }

    /// Total changed lines (`insertions + deletions`).
    #[must_use]
    pub const fn total_changes(self) -> usize {
        self.insertions.saturating_add(self.deletions)
    }

    /// Signed net line count change (`insertions as isize - deletions as isize`).
    #[must_use]
    pub fn net_line_delta(self) -> isize {
        (self.insertions as isize).saturating_sub(self.deletions as isize)
    }

    /// Combines two [`DiffStats`] summaries across multiple changed files.
    #[must_use]
    pub const fn combine(self, other: Self) -> Self {
        Self {
            hunk_count: self.hunk_count.saturating_add(other.hunk_count),
            insertions: self.insertions.saturating_add(other.insertions),
            deletions: self.deletions.saturating_add(other.deletions),
            context_lines: self.context_lines.saturating_add(other.context_lines),
        }
    }

    /// Formats a proportional ASCII `++++----` diffstat bar capped at `bar_width` glyphs.
    #[must_use]
    pub fn format_stat_bar(self, bar_width: usize) -> String {
        let total = self.total_changes();
        if total == 0 || bar_width == 0 {
            return String::new();
        }
        let width = total.min(bar_width);
        let mut plus_cols = (self.insertions.saturating_mul(width)) / total;
        let mut minus_cols = width.saturating_sub(plus_cols);
        if self.insertions > 0 && plus_cols == 0 {
            plus_cols = 1;
            minus_cols = width.saturating_sub(1);
        }
        if self.deletions > 0 && minus_cols == 0 && width > 1 {
            minus_cols = 1;
            plus_cols = width.saturating_sub(1);
        }
        format!("{}{}", "+".repeat(plus_cols), "-".repeat(minus_cols))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Result;

    #[test]
    fn computes_diff_stats_and_proportional_stat_bar() -> Result<()> {
        let hunk = UnifiedHunk::parse(
            "@@ -1,3 +1,4 @@ fn main()",
            &[" fn main() {", "-    old();", "+    new_a();", "+    new_b();", " }"],
        )?;
        let stats = DiffStats::from_hunks(&[hunk]);
        assert_eq!(stats.insertions, 2);
        assert_eq!(stats.deletions, 1);
        assert_eq!(stats.net_line_delta(), 1);
        assert_eq!(stats.format_stat_bar(6), "++-");
        Ok(())
    }
}
