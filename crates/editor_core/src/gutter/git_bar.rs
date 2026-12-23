//! Module `editor_core::gutter::git_bar`.
//!
//! Domain responsibility: deriving per-line [`GitGutterMark`] stripes from diff
//! line-change hunks, aggregating adjacent markers into contiguous gutter spans for
//! batched GPU quad rendering, and mapping gutter clicks back to diff hunk indices.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::gutter::gutter_model::GitGutterMark;

/// Minimal line-range diff hunk input needed to render git gutter indicators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHunkSpan {
    pub hunk_index: usize,
    pub old_lines: usize,
    pub new_start_line: usize,
    pub new_lines: usize,
}

/// Contiguous vertical bar segment emitted for batched GPUI gutter rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitGutterStripe {
    pub hunk_index: usize,
    pub start_line: usize,
    pub end_line_exclusive: usize,
    pub mark: GitGutterMark,
}

/// Converts a sorted slice of diff hunks into contiguous [`GitGutterStripe`] segments
/// and a per-line [`BTreeMap`] suitable for [`crate::gutter::gutter_model::GutterModel::set_git_marks`].
#[must_use]
pub fn build_git_gutter_layout(
    hunks: &[GitHunkSpan],
    total_lines: usize,
) -> (Vec<GitGutterStripe>, BTreeMap<usize, GitGutterMark>) {
    let mut stripes = Vec::new();
    let mut line_marks = BTreeMap::new();
    let max_line = total_lines.max(1);

    for hunk in hunks {
        let mark = classify_hunk(*hunk);
        if hunk.new_lines == 0 {
            let anchor = hunk.new_start_line.min(max_line.saturating_sub(1));
            stripes.push(GitGutterStripe {
                hunk_index: hunk.hunk_index,
                start_line: anchor,
                end_line_exclusive: anchor.saturating_add(1),
                mark,
            });
            line_marks.entry(anchor).or_insert(mark);
        } else {
            let start = hunk.new_start_line.min(max_line);
            let end = start.saturating_add(hunk.new_lines).min(max_line);
            if start < end {
                stripes.push(GitGutterStripe {
                    hunk_index: hunk.hunk_index,
                    start_line: start,
                    end_line_exclusive: end,
                    mark,
                });
                for line in start..end {
                    line_marks.insert(line, mark);
                }
            }
        }
    }

    debug!(
        target: "editor_core",
        stripes = stripes.len(),
        marked_lines = line_marks.len(),
        "computed git gutter bar layout"
    );
    (stripes, line_marks)
}

/// Finds the diff hunk covering `line` when a user clicks the git gutter lane.
#[must_use]
pub fn hunk_at_gutter_line(stripes: &[GitGutterStripe], line: usize) -> Option<usize> {
    stripes
        .iter()
        .find(|s| line >= s.start_line && line < s.end_line_exclusive)
        .map(|s| s.hunk_index)
}

fn classify_hunk(hunk: GitHunkSpan) -> GitGutterMark {
    if hunk.old_lines == 0 {
        GitGutterMark::Added
    } else if hunk.new_lines == 0 {
        GitGutterMark::DeletedAbove
    } else {
        GitGutterMark::Modified
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_added_modified_and_deleted_hunks_to_gutter_stripes() {
        let hunks = vec![
            GitHunkSpan {
                hunk_index: 0,
                old_lines: 0,
                new_start_line: 2,
                new_lines: 3,
            },
            GitHunkSpan {
                hunk_index: 1,
                old_lines: 2,
                new_start_line: 10,
                new_lines: 0,
            },
            GitHunkSpan {
                hunk_index: 2,
                old_lines: 1,
                new_start_line: 14,
                new_lines: 2,
            },
        ];

        let (stripes, marks) = build_git_gutter_layout(&hunks, 30);
        assert_eq!(stripes.len(), 3);
        assert_eq!(marks.get(&3), Some(&GitGutterMark::Added));
        assert_eq!(marks.get(&10), Some(&GitGutterMark::DeletedAbove));
        assert_eq!(marks.get(&15), Some(&GitGutterMark::Modified));
        assert_eq!(hunk_at_gutter_line(&stripes, 4), Some(0));
        assert_eq!(hunk_at_gutter_line(&stripes, 12), None);
    }
}
