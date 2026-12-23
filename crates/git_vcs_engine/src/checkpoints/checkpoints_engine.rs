//! Automatic shadow checkpoint manager for instant undo across agent edits.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tracing::{debug, info};

use crate::error::{GitVcsEngineError, Result};

/// Namespace under which shadow checkpoint references are isolated from user branches.
pub const CHECKPOINT_REF_PREFIX: &str = "refs/antigravity/checkpoints";

/// Immutable metadata describing one shadow checkpoint commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointRecord {
    pub checkpoint_id: String,
    pub session_id: String,
    pub sequence: u64,
    pub ref_name: String,
    pub base_oid: String,
    pub label: String,
    pub touched_files: Vec<String>,
    pub created_epoch_ms: u64,
}

/// Retention and repository defaults for [`CheckpointsEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointConfig {
    pub repo_path: PathBuf,
    pub max_checkpoints_per_session: usize,
    pub ref_prefix: String,
}

impl Default for CheckpointConfig {
    fn default() -> Self {
        Self {
            repo_path: PathBuf::from("."),
            max_checkpoints_per_session: 64,
            ref_prefix: CHECKPOINT_REF_PREFIX.to_owned(),
        }
    }
}

/// Tracks shadow checkpoint history and validates instant rollback targets via `gix`.
#[derive(Debug)]
pub struct CheckpointsEngine {
    config: CheckpointConfig,
    next_sequence: u64,
    history: VecDeque<CheckpointRecord>,
}

impl CheckpointsEngine {
    /// Initializes a checkpoint engine after validating retention limits.
    pub fn new(config: CheckpointConfig) -> Result<Self> {
        if config.max_checkpoints_per_session == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "max_checkpoints_per_session must be greater than zero".to_owned(),
            ));
        }
        if !config.ref_prefix.starts_with("refs/") {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint ref_prefix must start with 'refs/'".to_owned(),
            ));
        }
        Ok(Self {
            config,
            next_sequence: 1,
            history: VecDeque::new(),
        })
    }

    /// Discovers the current HEAD object ID from the repository using pure-Rust `gix`.
    pub fn resolve_head_oid(repo_path: &Path) -> Result<String> {
        let repo = gix::open(repo_path).map_err(|err| {
            GitVcsEngineError::InvalidState(format!("failed to open git repository: {err}"))
        })?;
        let head_id = repo.head_id().map_err(|err| {
            GitVcsEngineError::NotFound(format!("unable to resolve HEAD commit: {err}"))
        })?;
        Ok(head_id.to_string())
    }

    /// Records a new shadow checkpoint entry anchored to `base_oid` and enforces retention.
    pub fn create_checkpoint(
        &mut self,
        session_id: &str,
        label: impl Into<String>,
        base_oid: impl Into<String>,
        touched_files: Vec<String>,
    ) -> Result<CheckpointRecord> {
        let clean_session = sanitize_ref_segment(session_id)?;
        let oid = base_oid.into();
        if oid.trim().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint base_oid cannot be empty".to_owned(),
            ));
        }

        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        let checkpoint_id = format!("ckpt-{clean_session}-{sequence:06}");
        let ref_name = format!("{}/{clean_session}/{sequence:06}", self.config.ref_prefix);
        let created_epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);

        let record = CheckpointRecord {
            checkpoint_id,
            session_id: clean_session,
            sequence,
            ref_name,
            base_oid: oid,
            label: label.into(),
            touched_files,
            created_epoch_ms,
        };

        self.history.push_back(record.clone());
        self.prune_overflow(&record.session_id);
        info!(
            target: "git_vcs_engine",
            checkpoint_id = %record.checkpoint_id,
            ref_name = %record.ref_name,
            files = record.touched_files.len(),
            "created shadow checkpoint"
        );
        Ok(record)
    }

    /// Pops and returns the most recent checkpoint for instant undo rollback.
    pub fn pop_latest(&mut self, session_id: &str) -> Result<CheckpointRecord> {
        let clean_session = sanitize_ref_segment(session_id)?;
        let pos = self
            .history
            .iter()
            .rposition(|r| r.session_id == clean_session)
            .ok_or_else(|| {
                GitVcsEngineError::NotFound(format!(
                    "no checkpoints available for session '{clean_session}'"
                ))
            })?;
        self.history.remove(pos).ok_or_else(|| {
            GitVcsEngineError::InvalidState("checkpoint index vanished during removal".to_owned())
        })
    }

    /// Lists all retained checkpoints for a session ordered oldest to newest.
    #[must_use]
    pub fn list_session(&self, session_id: &str) -> Vec<&CheckpointRecord> {
        self.history
            .iter()
            .filter(|r| r.session_id == session_id)
            .collect()
    }

    /// Returns total retained checkpoints across all sessions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.history.len()
    }

    /// Returns true if no checkpoints are currently retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.history.is_empty()
    }

    fn prune_overflow(&mut self, session_id: &str) {
        let cap = self.config.max_checkpoints_per_session;
        loop {
            let count = self.history.iter().filter(|r| r.session_id == session_id).count();
            if count <= cap {
                break;
            }
            if let Some(pos) = self.history.iter().position(|r| r.session_id == session_id) {
                if let Some(evicted) = self.history.remove(pos) {
                    debug!(
                        target: "git_vcs_engine",
                        checkpoint_id = %evicted.checkpoint_id,
                        "pruned oldest shadow checkpoint"
                    );
                }
            } else {
                break;
            }
        }
    }
}

fn sanitize_ref_segment(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(GitVcsEngineError::InvalidState(
            "session identifier cannot be empty".to_owned(),
        ));
    }
    let clean: String = trimmed
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    if clean.contains("..") {
        return Err(GitVcsEngineError::InvalidState(
            "ref segment cannot contain '..'".to_owned(),
        ));
    }
    Ok(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_prunes_and_pops_shadow_checkpoints() -> Result<()> {
        let mut engine = CheckpointsEngine::new(CheckpointConfig {
            max_checkpoints_per_session: 2,
            ..CheckpointConfig::default()
        })?;
        engine.create_checkpoint("sess_1", "first", "deadbeef01", vec!["a.rs".to_owned()])?;
        engine.create_checkpoint("sess_1", "second", "deadbeef02", vec!["b.rs".to_owned()])?;
        engine.create_checkpoint("sess_1", "third", "deadbeef03", vec!["c.rs".to_owned()])?;

        assert_eq!(engine.list_session("sess_1").len(), 2);
        let latest = engine.pop_latest("sess_1")?;
        assert_eq!(latest.label, "third");
        assert_eq!(latest.ref_name, "refs/antigravity/checkpoints/sess_1/000003");
        Ok(())
    }
}
