//! Module `editor_core::folding::fold_region`.
//!
//! Domain responsibility: multi-provider fold region reconciliation (user manual,
//! Tree-sitter syntax, marker, and indent fallback), auto-collapse policies on
//! file open, nesting depth computation, and persisted collapsed-span state.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

use super::fold_range::{FoldKind, FoldRange};

/// Provider priority governing conflict resolution when fold ranges partially overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoldSourcePriority {
    IndentationFallback = 0,
    ExplicitMarker = 1,
    #[default]
    TreeSitterSyntax = 2,
    UserManual = 3,
}

/// Auto-collapse and minimum-height policy applied when opening or re-parsing a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldCollapsePolicy {
    pub collapse_imports_on_open: bool,
    pub collapse_comments_min_lines: Option<usize>,
    pub min_fold_lines: usize,
    pub preserve_user_overrides: bool,
}

impl Default for FoldCollapsePolicy {
    fn default() -> Self {
        Self {
            collapse_imports_on_open: false,
            collapse_comments_min_lines: Some(12),
            min_fold_lines: 2,
            preserve_user_overrides: true,
        }
    }
}

impl FoldCollapsePolicy {
    /// Validates minimum fold span thresholds.
    pub fn validate(&self) -> Result<()> {
        if self.min_fold_lines < 2 {
            return Err(EditorCoreError::InvalidState(
                "min_fold_lines must be at least 2".to_owned(),
            ));
        }
        if let Some(comment_min) = self.collapse_comments_min_lines {
            if comment_min < 2 {
                return Err(EditorCoreError::InvalidState(
                    "collapse_comments_min_lines must be >= 2 when enabled".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Evaluates whether a newly discovered region should start collapsed on file open.
    #[must_use]
    pub fn should_auto_collapse(&self, range: &FoldRange) -> bool {
        match range.kind {
            FoldKind::Imports => self.collapse_imports_on_open,
            FoldKind::Comment => self
                .collapse_comments_min_lines
                .is_some_and(|min| range.hidden_line_count().saturating_add(1) >= min),
            FoldKind::Region | FoldKind::SyntaxBlock | FoldKind::Indent => false,
        }
    }
}

/// Reconciled fold region carrying provenance, computed nesting depth, and override flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldRegionRecord {
    pub range: FoldRange,
    pub source: FoldSourcePriority,
    pub nesting_depth: u16,
    pub user_pinned: bool,
}

/// Compact workspace-persisted collapse state keyed by `(start_line, end_line)`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PersistedFoldState {
    pub file_path: String,
    pub collapsed_spans: Vec<(usize, usize)>,
}

/// Reconciles candidate folds from syntax/markers/indent while preserving user overrides.
#[derive(Debug, Default)]
pub struct FoldRegionReconciler;

impl FoldRegionReconciler {
    /// Merges candidate fold regions, resolves non-nested conflicts by priority,
    /// preserves previous collapse states, and computes nesting depths.
    pub fn reconcile(
        existing: &[FoldRegionRecord],
        candidates: Vec<(FoldRange, FoldSourcePriority)>,
        policy: FoldCollapsePolicy,
        is_initial_open: bool,
    ) -> Result<Vec<FoldRegionRecord>> {
        policy.validate()?;

        let mut prior_collapsed: BTreeMap<(usize, usize), (bool, bool)> = BTreeMap::new();
        for rec in existing {
            prior_collapsed.insert(
                (rec.range.start_line, rec.range.end_line),
                (rec.range.collapsed, rec.user_pinned),
            );
        }

        let mut sorted = candidates;
        sorted.sort_by(|(ra, pa), (rb, pb)| {
            pb.cmp(pa)
                .then_with(|| ra.start_line.cmp(&rb.start_line))
                .then_with(|| rb.end_line.cmp(&ra.end_line))
        });

        let mut accepted: Vec<FoldRegionRecord> = Vec::new();
        let mut seen_spans: BTreeSet<(usize, usize)> = BTreeSet::new();

        for (mut range, source) in sorted {
            if range.hidden_line_count().saturating_add(1) < policy.min_fold_lines {
                continue;
            }
            let span = (range.start_line, range.end_line);
            if seen_spans.contains(&span) {
                continue;
            }
            if accepted.iter().any(|rec| rec.range.conflicts_with(&range)) {
                continue;
            }

            let mut user_pinned = false;
            if let Some(&(was_collapsed, was_pinned)) = prior_collapsed.get(&span) {
                if policy.preserve_user_overrides || was_pinned {
                    range.collapsed = was_collapsed;
                    user_pinned = was_pinned;
                }
            } else if is_initial_open && policy.should_auto_collapse(&range) {
                range.collapsed = true;
            }

            seen_spans.insert(span);
            accepted.push(FoldRegionRecord {
                range,
                source,
                nesting_depth: 0,
                user_pinned,
            });
        }

        accepted.sort_by(|a, b| {
            a.range
                .start_line
                .cmp(&b.range.start_line)
                .then_with(|| b.range.end_line.cmp(&a.range.end_line))
        });

        for i in 0..accepted.len() {
            let mut depth = 0u16;
            for j in 0..i {
                if accepted[j].range.contains(&accepted[i].range) {
                    depth = depth.saturating_add(1);
                }
            }
            accepted[i].nesting_depth = depth;
        }

        debug!(
            target: "editor_core",
            reconciled_count = accepted.len(),
            "reconciled code fold regions"
        );
        Ok(accepted)
    }

    /// Snapshots all currently collapsed `(start_line, end_line)` spans for disk persistence.
    #[must_use]
    pub fn export_persisted_state(
        file_path: impl Into<String>,
        regions: &[FoldRegionRecord],
    ) -> PersistedFoldState {
        let collapsed_spans = regions
            .iter()
            .filter(|r| r.range.collapsed)
            .map(|r| (r.range.start_line, r.range.end_line))
            .collect();
        PersistedFoldState {
            file_path: file_path.into(),
            collapsed_spans,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconciles_priorities_nesting_depth_and_preserves_collapsed_state() -> Result<()> {
        let outer = FoldRange::new(0, 20, FoldKind::SyntaxBlock, "{ ... }")?;
        let inner = FoldRange::new(4, 12, FoldKind::SyntaxBlock, "{ ... }")?;
        let conflicting_indent = FoldRange::new(8, 16, FoldKind::Indent, "...")?;
        let imports = FoldRange::new(1, 3, FoldKind::Imports, "use ...")?;

        let policy = FoldCollapsePolicy {
            collapse_imports_on_open: true,
            ..FoldCollapsePolicy::default()
        };

        let initial = FoldRegionReconciler::reconcile(
            &[],
            vec![
                (outer.clone(), FoldSourcePriority::TreeSitterSyntax),
                (inner.clone(), FoldSourcePriority::TreeSitterSyntax),
                (conflicting_indent, FoldSourcePriority::IndentationFallback),
                (imports, FoldSourcePriority::TreeSitterSyntax),
            ],
            policy,
            true,
        )?;

        assert_eq!(initial.len(), 3);
        assert_eq!(initial[0].nesting_depth, 0);
        assert_eq!(initial[1].nesting_depth, 1);
        assert!(initial[1].range.collapsed);
        assert_eq!(initial[2].nesting_depth, 1);

        let mut edited = initial;
        edited[2].range.collapsed = true;
        edited[2].user_pinned = true;

        let re_parsed = FoldRegionReconciler::reconcile(
            &edited,
            vec![
                (outer, FoldSourcePriority::TreeSitterSyntax),
                (inner, FoldSourcePriority::TreeSitterSyntax),
            ],
            policy,
            false,
        )?;
        assert_eq!(re_parsed.len(), 2);
        assert!(re_parsed[1].range.collapsed);
        assert!(re_parsed[1].user_pinned);

        let persisted = FoldRegionReconciler::export_persisted_state("src/lib.rs", &re_parsed);
        assert_eq!(persisted.collapsed_spans, vec![(4, 12)]);
        Ok(())
    }
}
