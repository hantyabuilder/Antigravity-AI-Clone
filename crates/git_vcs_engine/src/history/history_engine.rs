//! In-memory Git commit DAG traversal powering log queries, ancestry checks, and merge-base lookup.

use std::collections::{BTreeMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GitVcsEngineError, Result};

/// Metadata snapshot of a single commit vertex in the repository graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitRecord {
    pub id: String,
    pub parents: Vec<String>,
    pub author: String,
    pub timestamp_s: u64,
    pub subject: String,
    pub changed_paths: Vec<String>,
}

/// Directed commit graph supporting log traversal, file-scoped history, and common merge bases.
#[derive(Debug, Clone, Default)]
pub struct HistoryEngine {
    commits: BTreeMap<String, CommitRecord>,
}

impl HistoryEngine {
    /// Creates an empty commit history graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or replaces a commit node inside the history DAG.
    pub fn insert_commit(&mut self, record: CommitRecord) -> Result<()> {
        if record.id.trim().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "commit id cannot be empty".to_owned(),
            ));
        }
        self.commits.insert(record.id.clone(), record);
        Ok(())
    }

    /// Lists commits reachable from `head_id`, newest-timestamp first, up to `limit`.
    pub fn log(&self, head_id: &str, limit: usize) -> Result<Vec<&CommitRecord>> {
        if !self.commits.contains_key(head_id) {
            return Err(GitVcsEngineError::NotFound(format!(
                "commit '{head_id}' not found"
            )));
        }
        let mut reachable: Vec<&CommitRecord> = self
            .collect_ancestors(head_id)
            .into_iter()
            .filter_map(|id| self.commits.get(&id))
            .collect();
        reachable.sort_by(|a, b| {
            b.timestamp_s
                .cmp(&a.timestamp_s)
                .then_with(|| a.id.cmp(&b.id))
        });
        reachable.truncate(limit);
        debug!(target: "git_vcs_engine", head = head_id, returned = reachable.len(), "queried commit log");
        Ok(reachable)
    }

    /// Returns reachable commits touching `path`, newest first.
    pub fn file_log(&self, head_id: &str, path: &str, limit: usize) -> Result<Vec<&CommitRecord>> {
        let all = self.log(head_id, usize::MAX)?;
        let filtered: Vec<&CommitRecord> = all
            .into_iter()
            .filter(|c| c.changed_paths.iter().any(|p| p == path))
            .take(limit)
            .collect();
        Ok(filtered)
    }

    /// Returns `true` when `ancestor_id` is reachable by walking parents from `descendant_id`.
    #[must_use]
    pub fn is_ancestor(&self, ancestor_id: &str, descendant_id: &str) -> bool {
        self.collect_ancestors(descendant_id).contains(ancestor_id)
    }

    /// Finds the newest common ancestor shared by `left_id` and `right_id`.
    pub fn merge_base(&self, left_id: &str, right_id: &str) -> Result<Option<&CommitRecord>> {
        if !self.commits.contains_key(left_id) {
            return Err(GitVcsEngineError::NotFound(format!(
                "commit '{left_id}' not found"
            )));
        }
        if !self.commits.contains_key(right_id) {
            return Err(GitVcsEngineError::NotFound(format!(
                "commit '{right_id}' not found"
            )));
        }
        let left_anc = self.collect_ancestors(left_id);
        let right_anc = self.collect_ancestors(right_id);

        let best = left_anc
            .intersection(&right_anc)
            .filter_map(|id| self.commits.get(id))
            .max_by(|a, b| a.timestamp_s.cmp(&b.timestamp_s).then_with(|| a.id.cmp(&b.id)));
        Ok(best)
    }

    fn collect_ancestors(&self, start_id: &str) -> HashSet<String> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        if self.commits.contains_key(start_id) {
            visited.insert(start_id.to_owned());
            queue.push_back(start_id.to_owned());
        }
        while let Some(cur) = queue.pop_front() {
            if let Some(record) = self.commits.get(&cur) {
                for parent in &record.parents {
                    if self.commits.contains_key(parent) && visited.insert(parent.clone()) {
                        queue.push_back(parent.clone());
                    }
                }
            }
        }
        visited
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(id: &str, parents: &[&str], ts: u64, paths: &[&str]) -> CommitRecord {
        CommitRecord {
            id: id.to_owned(),
            parents: parents.iter().map(|s| (*s).to_owned()).collect(),
            author: "dev".to_owned(),
            timestamp_s: ts,
            subject: id.to_owned(),
            changed_paths: paths.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    #[test]
    fn resolves_log_file_history_ancestry_and_merge_base() -> Result<()> {
        let mut hist = HistoryEngine::new();
        hist.insert_commit(commit("c0", &[], 10, &["src/lib.rs"]))?;
        hist.insert_commit(commit("c1", &["c0"], 20, &["src/a.rs"]))?;
        hist.insert_commit(commit("c2", &["c1"], 30, &["src/lib.rs"]))?;
        hist.insert_commit(commit("c3", &["c1"], 35, &["src/b.rs"]))?;

        assert!(hist.is_ancestor("c0", "c3"));
        assert!(!hist.is_ancestor("c2", "c3"));
        assert_eq!(hist.merge_base("c2", "c3")?.map(|c| c.id.as_str()), Some("c1"));
        assert_eq!(hist.file_log("c2", "src/lib.rs", 10)?.len(), 2);
        assert_eq!(hist.log("c2", 2)?.len(), 2);
        Ok(())
    }
}
