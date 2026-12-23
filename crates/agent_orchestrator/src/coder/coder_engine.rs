//! Module `agent_orchestrator::coder::coder_engine`.
//!
//! Domain responsibility: transactional search/replace patch staging engine
//! for the Coder specialist, enforcing path containment, unambiguous hunk
//! matching, atomic apply semantics, and line-delta reporting.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Single exact search/replace edit applied to a workspace file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchHunk {
    pub path: String,
    pub target: String,
    pub replacement: String,
    pub replace_all: bool,
}

/// Complete file creation or overwrite operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileWrite {
    pub path: String,
    pub content: String,
    pub allow_overwrite: bool,
}

/// Batched edit plan executed atomically by [`CoderEngine::stage_batch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditBatch {
    pub batch_id: String,
    pub hunks: Vec<PatchHunk>,
    pub writes: Vec<FileWrite>,
}

/// Per-file summary emitted after staging an [`EditBatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDelta {
    pub path: String,
    pub added_lines: usize,
    pub removed_lines: usize,
    pub created: bool,
}

/// Atomically staged workspace changes ready for disk flush or review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedPatch {
    pub batch_id: String,
    pub updated_files: BTreeMap<String, String>,
    pub deltas: Vec<FileDelta>,
    pub total_added: usize,
    pub total_removed: usize,
}

/// Guardrail configuration for [`CoderEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderConfig {
    pub max_files_per_batch: usize,
    pub max_file_bytes: usize,
    pub require_unique_match: bool,
}

impl Default for CoderConfig {
    fn default() -> Self {
        Self {
            max_files_per_batch: 64,
            max_file_bytes: 2 * 1024 * 1024,
            require_unique_match: true,
        }
    }
}

/// Validates and stages code edits atomically before touching disk.
#[derive(Debug, Clone)]
pub struct CoderEngine {
    config: CoderConfig,
}

impl CoderEngine {
    /// Creates a new Coder patch engine with validated limits.
    pub fn new(config: CoderConfig) -> Result<Self> {
        if config.max_files_per_batch == 0 || config.max_file_bytes == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "coder limits must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "agent_orchestrator",
            max_files = config.max_files_per_batch,
            "initialized CoderEngine"
        );
        Ok(Self { config })
    }

    /// Validates and applies an [`EditBatch`] onto a cloned snapshot of `workspace_files`.
    /// Either every edit succeeds or an error is returned with no partial mutation.
    pub fn stage_batch(
        &self,
        workspace_files: &BTreeMap<String, String>,
        batch: &EditBatch,
    ) -> Result<StagedPatch> {
        if batch.batch_id.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "edit batch_id must not be empty".to_owned(),
            ));
        }
        if batch.hunks.is_empty() && batch.writes.is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "edit batch must contain at least one hunk or write".to_owned(),
            ));
        }

        let mut working: BTreeMap<String, String> = BTreeMap::new();
        let mut created_flags: BTreeMap<String, bool> = BTreeMap::new();
        let mut originals: BTreeMap<String, Option<&str>> = BTreeMap::new();

        for write in &batch.writes {
            let norm = validate_relative_path(&write.path)?;
            if write.content.len() > self.config.max_file_bytes {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "file '{norm}' exceeds max_file_bytes ({})",
                    self.config.max_file_bytes
                )));
            }
            let existed = workspace_files.contains_key(&norm) || working.contains_key(&norm);
            if existed && !write.allow_overwrite {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "refusing to overwrite existing file '{norm}'"
                )));
            }
            originals
                .entry(norm.clone())
                .or_insert_with(|| workspace_files.get(&norm).map(String::as_str));
            created_flags.entry(norm.clone()).or_insert(!existed);
            working.insert(norm, write.content.clone());
        }

        for hunk in &batch.hunks {
            let norm = validate_relative_path(&hunk.path)?;
            if hunk.target.is_empty() {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "patch hunk for '{norm}' has an empty target"
                )));
            }
            let current = if let Some(buf) = working.get(&norm) {
                buf.clone()
            } else {
                let disk = workspace_files
                    .get(&norm)
                    .ok_or_else(|| AgentOrchestratorError::NotFound(format!("file '{norm}'")))?;
                originals.entry(norm.clone()).or_insert(Some(disk.as_str()));
                created_flags.entry(norm.clone()).or_insert(false);
                disk.clone()
            };

            let match_count = current.matches(&hunk.target).count();
            if match_count == 0 {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "patch target not found in '{norm}'"
                )));
            }
            if !hunk.replace_all && self.config.require_unique_match && match_count > 1 {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "patch target is ambiguous in '{norm}' ({match_count} matches)"
                )));
            }

            let updated = if hunk.replace_all {
                current.replace(&hunk.target, &hunk.replacement)
            } else {
                current.replacen(&hunk.target, &hunk.replacement, 1)
            };
            if updated.len() > self.config.max_file_bytes {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "patched file '{norm}' exceeds max_file_bytes"
                )));
            }
            working.insert(norm, updated);
        }

        if working.len() > self.config.max_files_per_batch {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "batch touches {} files, exceeding limit {}",
                working.len(),
                self.config.max_files_per_batch
            )));
        }

        let mut deltas = Vec::with_capacity(working.len());
        let mut total_added = 0usize;
        let mut total_removed = 0usize;

        for (path, new_content) in &working {
            let old_content = originals.get(path).copied().flatten().unwrap_or("");
            let (added, removed) = compute_line_delta(old_content, new_content);
            let created = created_flags.get(path).copied().unwrap_or(false);
            total_added = total_added.saturating_add(added);
            total_removed = total_removed.saturating_add(removed);
            deltas.push(FileDelta {
                path: path.clone(),
                added_lines: added,
                removed_lines: removed,
                created,
            });
        }

        Ok(StagedPatch {
            batch_id: batch.batch_id.clone(),
            updated_files: working,
            deltas,
            total_added,
            total_removed,
        })
    }
}

fn validate_relative_path(raw: &str) -> Result<String> {
    let trimmed = raw.trim().replace('\\', "/");
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return Err(AgentOrchestratorError::InvalidState(format!(
            "patch path must be non-empty and relative: '{raw}'"
        )));
    }
    if trimmed.contains('\0') {
        return Err(AgentOrchestratorError::InvalidState(format!(
            "patch path contains null byte: '{raw}'"
        )));
    }
    let mut parts = Vec::new();
    for segment in trimmed.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "patch path must not traverse parent directories: '{raw}'"
            )));
        }
        parts.push(segment);
    }
    if parts.is_empty() {
        return Err(AgentOrchestratorError::InvalidState(format!(
            "patch path resolves to empty: '{raw}'"
        )));
    }
    Ok(parts.join("/"))
}

fn compute_line_delta(old_text: &str, new_text: &str) -> (usize, usize) {
    let mut old_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for line in old_text.lines() {
        *old_counts.entry(line).or_insert(0) += 1;
    }
    let mut added = 0usize;
    for line in new_text.lines() {
        let mut matched = false;
        if let Some(count) = old_counts.get_mut(line) {
            if *count > 0 {
                *count -= 1;
                matched = true;
            }
        }
        if !matched {
            added = added.saturating_add(1);
        }
    }
    let removed = old_counts.values().copied().sum();
    (added, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stages_unique_hunk_and_new_file_atomically() -> Result<()> {
        let engine = CoderEngine::new(CoderConfig::default())?;
        let mut ws = BTreeMap::new();
        ws.insert("src/lib.rs".to_owned(), "pub fn answer() -> u32 {\n    41\n}\n".to_owned());

        let batch = EditBatch {
            batch_id: "b1".to_owned(),
            hunks: vec![PatchHunk {
                path: "src/lib.rs".to_owned(),
                target: "41".to_owned(),
                replacement: "42".to_owned(),
                replace_all: false,
            }],
            writes: vec![FileWrite {
                path: "src/note.md".to_owned(),
                content: "updated\n".to_owned(),
                allow_overwrite: false,
            }],
        };

        let staged = engine.stage_batch(&ws, &batch)?;
        assert_eq!(staged.updated_files.len(), 2);
        assert!(staged.updated_files["src/lib.rs"].contains("42"));
        assert_eq!(staged.total_added, 2);
        assert_eq!(staged.total_removed, 1);
        Ok(())
    }

    #[test]
    fn rejects_ambiguous_hunk_and_path_traversal() -> Result<()> {
        let engine = CoderEngine::new(CoderConfig::default())?;
        let mut ws = BTreeMap::new();
        ws.insert("a.rs".to_owned(), "foo\nfoo\n".to_owned());

        let amb = EditBatch {
            batch_id: "amb".to_owned(),
            hunks: vec![PatchHunk {
                path: "a.rs".to_owned(),
                target: "foo".to_owned(),
                replacement: "bar".to_owned(),
                replace_all: false,
            }],
            writes: Vec::new(),
        };
        assert!(engine.stage_batch(&ws, &amb).is_err());

        let escape = EditBatch {
            batch_id: "esc".to_owned(),
            hunks: Vec::new(),
            writes: vec![FileWrite {
                path: "../secret.rs".to_owned(),
                content: "nope".to_owned(),
                allow_overwrite: true,
            }],
        };
        assert!(engine.stage_batch(&ws, &escape).is_err());
        Ok(())
    }
}
