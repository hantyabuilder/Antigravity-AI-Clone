//! Persistent workspace memory store backing `AGENTS.md` and `.agents/` rules.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Precedence scope determining rule ordering when injecting memory into prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryScope {
    Global = 0,
    Workspace = 1,
    Directory = 2,
    Task = 3,
}

/// Individual rule, decision, or convention retained across agent sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub key: String,
    pub scope: MemoryScope,
    pub path_glob: Option<String>,
    pub content: String,
    pub priority: u16,
}

/// In-memory and serializable rule store injected into specialist agent system prompts.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryStore {
    entries: BTreeMap<String, MemoryEntry>,
}

impl MemoryStore {
    /// Creates an empty memory store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or updates a named memory rule after validating non-empty content.
    pub fn upsert(&mut self, entry: MemoryEntry) -> Result<()> {
        if entry.key.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "memory entry key cannot be empty".to_owned(),
            ));
        }
        if entry.content.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "memory entry content cannot be empty".to_owned(),
            ));
        }
        self.entries.insert(entry.key.clone(), entry);
        Ok(())
    }

    /// Removes a rule by key, returning true if present.
    pub fn remove(&mut self, key: &str) -> bool {
        self.entries.remove(key).is_some()
    }

    /// Parses bulleted rules from an `AGENTS.md` Markdown file into workspace-scoped entries.
    pub fn load_agents_markdown(&mut self, markdown: &str) -> usize {
        let mut loaded = 0usize;
        for (idx, line) in markdown.lines().enumerate() {
            let trimmed = line.trim();
            let Some(rule) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) else {
                continue;
            };
            let clean = rule.trim();
            if clean.is_empty() {
                continue;
            }
            let key = format!("agents_md_{idx:03}");
            self.entries.insert(
                key.clone(),
                MemoryEntry {
                    key,
                    scope: MemoryScope::Workspace,
                    path_glob: None,
                    content: clean.to_owned(),
                    priority: 50,
                },
            );
            loaded += 1;
        }
        loaded
    }

    /// Renders highest-priority rules applicable to `active_path` within `max_tokens`.
    #[must_use]
    pub fn render_prompt_context(&self, active_path: Option<&str>, max_tokens: usize) -> String {
        let mut relevant: Vec<&MemoryEntry> = self
            .entries
            .values()
            .filter(|e| match (&e.path_glob, active_path) {
                (None, _) => true,
                (Some(prefix), Some(path)) => path.starts_with(prefix.as_str()),
                (Some(_), None) => false,
            })
            .collect();

        relevant.sort_by(|a, b| {
            b.scope
                .cmp(&a.scope)
                .then_with(|| b.priority.cmp(&a.priority))
                .then_with(|| a.key.cmp(&b.key))
        });

        let char_cap = max_tokens.saturating_mul(4);
        let mut out = String::new();
        for entry in relevant {
            let line = format!("- [{}] {}\n", entry.key, entry.content);
            if out.len().saturating_add(line.len()) > char_cap {
                break;
            }
            let _ = out.write_str(&line);
        }
        out
    }

    /// Total stored rule count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns true if no rules are currently stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_agents_md_and_filters_by_directory_prefix() -> Result<()> {
        let mut store = MemoryStore::new();
        assert_eq!(store.load_agents_markdown("# Rules\n- Deny unwrap\n- Edition 2024\n"), 2);
        store.upsert(MemoryEntry {
            key: "rope_rule".to_owned(),
            scope: MemoryScope::Directory,
            path_glob: Some("crates/editor_core/".to_owned()),
            content: "Check UTF-8 boundaries before slicing".to_owned(),
            priority: 100,
        })?;
        let ctx_editor = store.render_prompt_context(Some("crates/editor_core/src/rope/buffer.rs"), 200);
        assert!(ctx_editor.contains("rope_rule"));
        assert!(ctx_editor.contains("Deny unwrap"));
        let ctx_other = store.render_prompt_context(Some("crates/llm_router/src/lib.rs"), 200);
        assert!(!ctx_other.contains("rope_rule"));
        Ok(())
    }
}
