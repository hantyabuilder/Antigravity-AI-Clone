//! Module `agent_orchestrator::memory::memory_engine`.
//!
//! Domain responsibility: rich semantic memory retrieval, salience decay ranking,
//! conflict resolution across `Global`/`Workspace`/`Directory`/`Task` scopes,
//! and token-budgeted prompt injection planning.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;

use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};

use super::memory_store::MemoryScope;
use super::memory_types::{
    ConflictResolution, MemoryInjectionPlan, MemoryQuery, MemoryRecord,
};

/// Default salience decay half-life (7 days in milliseconds).
pub const DEFAULT_MEMORY_HALF_LIFE_MS: u64 = 7 * 24 * 60 * 60 * 1000;

/// Stateful workspace & episodic memory engine powering agent system prompts.
#[derive(Debug, Clone)]
pub struct MemoryEngine {
    records: BTreeMap<String, MemoryRecord>,
    half_life_ms: u64,
}

impl Default for MemoryEngine {
    fn default() -> Self {
        Self {
            records: BTreeMap::new(),
            half_life_ms: DEFAULT_MEMORY_HALF_LIFE_MS,
        }
    }
}

impl MemoryEngine {
    /// Constructs a memory engine with a validated salience decay half-life.
    pub fn new(half_life_ms: u64) -> Result<Self> {
        if half_life_ms == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "memory salience half_life_ms must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            records: BTreeMap::new(),
            half_life_ms,
        })
    }

    /// Inserts or replaces a validated [`MemoryRecord`].
    pub fn upsert_record(&mut self, record: MemoryRecord) -> Result<()> {
        record.validate()?;
        self.records.insert(record.id.clone(), record);
        Ok(())
    }

    /// Marks an old memory record as superseded by a newer record ID.
    pub fn supersede(&mut self, old_id: &str, replacement_id: &str) -> Result<()> {
        if !self.records.contains_key(replacement_id) {
            return Err(AgentOrchestratorError::NotFound(format!(
                "replacement memory record '{replacement_id}' not found"
            )));
        }
        let target = self.records.get_mut(old_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!("memory record '{old_id}' not found"))
        })?;
        target.superseded_by = Some(replacement_id.to_owned());
        Ok(())
    }

    /// Total stored record count (including superseded entries).
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` when the engine stores no records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Selects and formats top-ranked memory records fitting within `query.max_tokens`.
    pub fn assemble_prompt_injection(
        &mut self,
        query: &MemoryQuery,
    ) -> (String, MemoryInjectionPlan) {
        let mut candidates: Vec<MemoryRecord> = self
            .records
            .values()
            .filter(|rec| Self::matches_query(rec, query))
            .cloned()
            .collect();

        let mut conflict_overrides = 0usize;
        if query.conflict_policy != ConflictResolution::AppendDistinct {
            let (deduped, overrides) =
                self.resolve_conflicts(candidates, query.conflict_policy);
            candidates = deduped;
            conflict_overrides = overrides;
        }

        let now_ms = query.now_ms;
        let half_life = self.half_life_ms;
        candidates.sort_by(|a, b| {
            let rank_a = a.effective_rank(now_ms, half_life);
            let rank_b = b.effective_rank(now_ms, half_life);
            rank_b
                .total_cmp(&rank_a)
                .then_with(|| b.last_accessed_ms.cmp(&a.last_accessed_ms))
                .then_with(|| a.id.cmp(&b.id))
        });

        let mut plan = MemoryInjectionPlan {
            conflict_overrides,
            ..MemoryInjectionPlan::default()
        };
        let mut rendered = String::new();
        let mut chosen_ids: Vec<String> = Vec::new();

        for rec in &candidates {
            let cost = rec.token_estimate.max(1);
            if plan.total_tokens.saturating_add(cost) > query.max_tokens {
                plan.dropped_for_budget = plan.dropped_for_budget.saturating_add(1);
                continue;
            }
            let _ = writeln!(rendered, "- [{}::{:?}] {}", rec.key, rec.scope, rec.content);
            plan.total_tokens = plan.total_tokens.saturating_add(cost);
            plan.selected_ids.push(rec.id.clone());
            chosen_ids.push(rec.id.clone());
        }

        for id in chosen_ids {
            if let Some(entry) = self.records.get_mut(&id) {
                entry.mark_accessed(query.now_ms);
            }
        }

        debug!(
            target: "agent_orchestrator",
            selected = plan.selected_ids.len(),
            dropped = plan.dropped_for_budget,
            tokens = plan.total_tokens,
            "assembled memory prompt injection"
        );
        (rendered, plan)
    }

    fn matches_query(rec: &MemoryRecord, query: &MemoryQuery) -> bool {
        if !query.include_superseded && rec.superseded_by.is_some() {
            return false;
        }
        if let Some(min_scope) = query.min_scope {
            if rec.scope < min_scope {
                return false;
            }
        }
        if !query.kinds.is_empty() && !query.kinds.contains(&rec.kind) {
            return false;
        }
        if !rec.matches_path(query.active_path.as_deref()) {
            return false;
        }
        if !query.required_tags.is_empty() {
            let tag_set: HashSet<&str> = rec.tags.iter().map(|t| t.as_str()).collect();
            for req in &query.required_tags {
                let normalized = req.trim().to_ascii_lowercase();
                if !tag_set.contains(normalized.as_str()) {
                    return false;
                }
            }
        }
        true
    }

    fn resolve_conflicts(
        &self,
        records: Vec<MemoryRecord>,
        policy: ConflictResolution,
    ) -> (Vec<MemoryRecord>, usize) {
        let mut winners: BTreeMap<String, MemoryRecord> = BTreeMap::new();
        let mut overrides = 0usize;

        for rec in records {
            if let Some(existing) = winners.get(&rec.key) {
                overrides = overrides.saturating_add(1);
                let replace = match policy {
                    ConflictResolution::HigherScopeWins => {
                        rec.scope > existing.scope
                            || (rec.scope == existing.scope
                                && rec.salience.value() > existing.salience.value())
                    }
                    ConflictResolution::HigherSalienceWins => {
                        rec.salience.value() > existing.salience.value()
                    }
                    ConflictResolution::MostRecentWins => {
                        rec.last_accessed_ms > existing.last_accessed_ms
                    }
                    ConflictResolution::AppendDistinct => false,
                };
                if replace {
                    winners.insert(rec.key.clone(), rec);
                }
            } else {
                winners.insert(rec.key.clone(), rec);
            }
        }

        (winners.into_values().collect(), overrides)
    }

    /// Removes all task-scoped transient memories once a mission finishes.
    pub fn purge_task_scope(&mut self) -> usize {
        let before = self.records.len();
        self.records.retain(|_, r| r.scope != MemoryScope::Task);
        before.saturating_sub(self.records.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::memory_types::{MemoryKind, MemorySource, MemoryTag, SalienceScore};

    fn make_record(
        id: &str,
        key: &str,
        scope: MemoryScope,
        content: &str,
        salience: f32,
    ) -> Result<MemoryRecord> {
        Ok(MemoryRecord {
            id: id.to_owned(),
            key: key.to_owned(),
            scope,
            kind: MemoryKind::Convention,
            source: MemorySource::UserExplicit,
            path_globs: Vec::new(),
            tags: vec![MemoryTag::new("rust")?],
            content: content.to_owned(),
            salience: SalienceScore::new(salience)?,
            pinned: false,
            created_at_ms: 100,
            last_accessed_ms: 100,
            access_count: 0,
            superseded_by: None,
            token_estimate: MemoryRecord::estimate_tokens(content),
        })
    }

    #[test]
    fn resolves_scope_conflicts_and_respects_token_budget() -> Result<()> {
        let mut engine = MemoryEngine::new(DEFAULT_MEMORY_HALF_LIFE_MS)?;
        engine.upsert_record(make_record(
            "m-global",
            "lint-rule",
            MemoryScope::Global,
            "Old global preference",
            0.9,
        )?)?;
        engine.upsert_record(make_record(
            "m-dir",
            "lint-rule",
            MemoryScope::Directory,
            "Directory override: forbid unwrap",
            0.7,
        )?)?;

        let (prompt, plan) = engine.assemble_prompt_injection(&MemoryQuery {
            max_tokens: 100,
            now_ms: 1_000,
            ..MemoryQuery::default()
        });
        assert_eq!(plan.conflict_overrides, 1);
        assert_eq!(plan.selected_ids, vec!["m-dir".to_owned()]);
        assert!(prompt.contains("Directory override: forbid unwrap"));
        assert!(!prompt.contains("Old global preference"));
        Ok(())
    }
}
