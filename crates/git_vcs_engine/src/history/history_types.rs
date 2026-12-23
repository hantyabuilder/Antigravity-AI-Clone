//! Module `git_vcs_engine::history::history_types`.
//!
//! Domain responsibility: commit log query filters, topological sorting modes,
//! diff-stat summaries per commit, and branch/tag decoration markers for the
//! repository history graph.

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

/// Ordering strategy applied when traversing commit ancestry graphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistorySortOrder {
    #[default]
    CommitTimestampDesc,
    TopologicalOrder,
    FirstParentOnly,
}

/// Filter predicates narrowing commit history log queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryQueryFilter {
    pub head_ref: String,
    pub path_filter: Option<String>,
    pub author_contains: Option<String>,
    pub subject_contains: Option<String>,
    pub since_timestamp_s: Option<u64>,
    pub until_timestamp_s: Option<u64>,
    pub limit: usize,
    pub sort_order: HistorySortOrder,
}

impl Default for HistoryQueryFilter {
    fn default() -> Self {
        Self {
            head_ref: "HEAD".to_owned(),
            path_filter: None,
            author_contains: None,
            subject_contains: None,
            since_timestamp_s: None,
            until_timestamp_s: None,
            limit: 100,
            sort_order: HistorySortOrder::CommitTimestampDesc,
        }
    }
}

impl HistoryQueryFilter {
    /// Validates non-empty head reference, non-zero limit, and non-inverted time bounds.
    pub fn validate(&self) -> Result<()> {
        if self.head_ref.trim().is_empty() || self.limit == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "history query head_ref cannot be empty and limit must be > 0".to_owned(),
            ));
        }
        if let Some(since) = self.since_timestamp_s {
            if let Some(until) = self.until_timestamp_s {
                if since > until {
                    return Err(GitVcsEngineError::InvalidState(format!(
                        "history query since_timestamp_s ({since}) exceeds until_timestamp_s ({until})"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Symbolic reference kind rendered beside a commit vertex in the graph UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefDecorationKind {
    Head,
    LocalBranch,
    RemoteBranch,
    Tag,
    CheckpointRef,
}

/// Named Git ref pointing at a commit OID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitRefDecoration {
    pub name: String,
    pub kind: RefDecorationKind,
    pub target_commit_id: String,
}

/// Compact per-commit insertion/deletion counts attached to graph entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CommitChangeStats {
    pub files_changed: usize,
    pub lines_added: usize,
    pub lines_deleted: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_history_filters_and_time_bounds() -> Result<()> {
        HistoryQueryFilter::default().validate()?;

        let bad_window = HistoryQueryFilter {
            since_timestamp_s: Some(2_000),
            until_timestamp_s: Some(1_000),
            ..HistoryQueryFilter::default()
        };
        assert!(bad_window.validate().is_err());

        let zero_limit = HistoryQueryFilter {
            limit: 0,
            ..HistoryQueryFilter::default()
        };
        assert!(zero_limit.validate().is_err());
        Ok(())
    }
}
