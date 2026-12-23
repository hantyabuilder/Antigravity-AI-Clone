//! Module `agent_orchestrator::memory::memory_types`.
//!
//! Domain responsibility: rich semantic memory schemas, provenance tags,
//! exponential salience decay, conflict resolution policies, and token-budgeted
//! prompt injection plans for persistent agent workspace memory.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

use super::memory_store::MemoryScope;

/// Semantic category describing how a memory record guides agent behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    Convention,
    ArchitectureDecision,
    UserPreference,
    FailureLesson,
    ToolPattern,
    EnvironmentFact,
}

/// Origin that produced a workspace or session memory record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemorySource {
    AgentsMarkdown { path: String },
    DotAgentsRule { file: String },
    UserExplicit,
    SelfCorrection { task_id: String },
    SessionReflection,
}

/// Policy applied when two memory entries target the same key or domain topic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    #[default]
    HigherScopeWins,
    HigherSalienceWins,
    MostRecentWins,
    AppendDistinct,
}

/// Normalized salience score clamped to `[0.0, 1.0]` supporting decay and reinforcement.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct SalienceScore(f32);

impl Default for SalienceScore {
    fn default() -> Self {
        Self(0.5)
    }
}

impl SalienceScore {
    /// Constructs a validated salience score within `[0.0, 1.0]`.
    pub fn new(value: f32) -> Result<Self> {
        if !value.is_finite() || value < 0.0 || value > 1.0 {
            return Err(AgentOrchestratorError::InvalidState(
                "salience score must be finite within [0.0, 1.0]".to_owned(),
            ));
        }
        Ok(Self(value))
    }

    /// Underlying scalar score in `[0.0, 1.0]`.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.0
    }

    /// Applies half-life exponential decay over `elapsed_ms` relative to `half_life_ms`.
    #[must_use]
    pub fn decayed(self, elapsed_ms: u64, half_life_ms: u64) -> Self {
        if half_life_ms == 0 || elapsed_ms == 0 {
            return self;
        }
        let exponent = (elapsed_ms as f64) / (half_life_ms as f64);
        let factor = 0.5_f64.powf(exponent);
        let scaled = ((self.0 as f64) * factor).clamp(0.0, 1.0) as f32;
        Self(scaled)
    }

    /// Boosts salience when a memory proves useful during a task.
    #[must_use]
    pub fn reinforce(self, boost: f32) -> Self {
        if !boost.is_finite() {
            return self;
        }
        Self((self.0 + boost).clamp(0.0, 1.0))
    }
}

/// Validated lowercase identifier tag attached to a memory record.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MemoryTag(String);

impl MemoryTag {
    /// Validates non-empty lowercase ASCII alphanumeric, `-`, or `_` tags.
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let trimmed = raw.into().trim().to_ascii_lowercase();
        if trimmed.is_empty() || trimmed.len() > 48 {
            return Err(AgentOrchestratorError::InvalidState(
                "memory tag length must be between 1 and 48 bytes".to_owned(),
            ));
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "memory tag '{trimmed}' contains unsupported characters"
            )));
        }
        Ok(Self(trimmed))
    }

    /// Borrowed tag string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Rich workspace or episodic memory entry with lifecycle metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MemoryRecord {
    pub id: String,
    pub key: String,
    pub scope: MemoryScope,
    pub kind: MemoryKind,
    pub source: MemorySource,
    pub path_globs: Vec<String>,
    pub tags: Vec<MemoryTag>,
    pub content: String,
    pub salience: SalienceScore,
    pub pinned: bool,
    pub created_at_ms: u64,
    pub last_accessed_ms: u64,
    pub access_count: u32,
    pub superseded_by: Option<String>,
    pub token_estimate: usize,
}

impl MemoryRecord {
    /// Estimates prompt tokens using a conservative 4-chars-per-token heuristic.
    #[must_use]
    pub fn estimate_tokens(text: &str) -> usize {
        text.len().div_ceil(4).max(1)
    }

    /// Validates required non-empty identifiers and body content.
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() || self.key.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "memory record id and key must not be empty".to_owned(),
            ));
        }
        if self.content.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "memory record content must not be empty".to_owned(),
            ));
        }
        Ok(())
    }

    /// Checks whether this record applies to `active_path`.
    #[must_use]
    pub fn matches_path(&self, active_path: Option<&str>) -> bool {
        if self.path_globs.is_empty() {
            return true;
        }
        let Some(path) = active_path else {
            return false;
        };
        let norm = path.replace('\\', "/");
        self.path_globs
            .iter()
            .any(|prefix| norm.starts_with(prefix.trim_end_matches('*')))
    }

    /// Computes time-decayed effective priority for prompt-slot ranking.
    #[must_use]
    pub fn effective_rank(&self, now_ms: u64, half_life_ms: u64) -> f32 {
        let base = if self.pinned {
            1.0
        } else {
            let elapsed = now_ms.saturating_sub(self.last_accessed_ms);
            self.salience.decayed(elapsed, half_life_ms).value()
        };
        let scope_bonus = (self.scope as u8 as f32) * 0.25;
        base + scope_bonus
    }

    /// Records a retrieval hit and reinforces salience slightly.
    pub fn mark_accessed(&mut self, now_ms: u64) {
        self.last_accessed_ms = self.last_accessed_ms.max(now_ms);
        self.access_count = self.access_count.saturating_add(1);
        self.salience = self.salience.reinforce(0.05);
    }
}

/// Filter and token-budget specification used when assembling agent prompt context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryQuery {
    pub active_path: Option<String>,
    pub required_tags: Vec<String>,
    pub min_scope: Option<MemoryScope>,
    pub kinds: Vec<MemoryKind>,
    pub max_tokens: usize,
    pub include_superseded: bool,
    pub conflict_policy: ConflictResolution,
    pub now_ms: u64,
}

impl Default for MemoryQuery {
    fn default() -> Self {
        Self {
            active_path: None,
            required_tags: Vec::new(),
            min_scope: None,
            kinds: Vec::new(),
            max_tokens: 1_500,
            include_superseded: false,
            conflict_policy: ConflictResolution::HigherScopeWins,
            now_ms: 0,
        }
    }
}

/// Result metadata describing which records fit into a prompt injection budget.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MemoryInjectionPlan {
    pub selected_ids: Vec<String>,
    pub total_tokens: usize,
    pub dropped_for_budget: usize,
    pub conflict_overrides: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salience_decay_and_reinforce_respect_bounds() -> Result<()> {
        let initial = SalienceScore::new(0.8)?;
        let half_life = 3_600_000;
        let after_one = initial.decayed(half_life, half_life);
        assert!((after_one.value() - 0.4).abs() < 0.01);

        let boosted = after_one.reinforce(0.9);
        assert!((boosted.value() - 1.0).abs() < f32::EPSILON);
        assert!(SalienceScore::new(1.5).is_err());
        Ok(())
    }

    #[test]
    fn validates_tags_and_path_scope_matching() -> Result<()> {
        let tag = MemoryTag::new("  Rust-MSRV_185 ")?;
        assert_eq!(tag.as_str(), "rust-msrv_185");
        assert!(MemoryTag::new("invalid tag!").is_err());

        let record = MemoryRecord {
            id: "mem-1".to_owned(),
            key: "msrv-rule".to_owned(),
            scope: MemoryScope::Directory,
            kind: MemoryKind::Convention,
            source: MemorySource::AgentsMarkdown {
                path: "crates/editor_core/AGENTS.md".to_owned(),
            },
            path_globs: vec!["crates/editor_core/*".to_owned()],
            tags: vec![tag],
            content: "Avoid let-chains so MSRV 1.85 builds cleanly.".to_owned(),
            salience: SalienceScore::new(0.9)?,
            pinned: false,
            created_at_ms: 1_000,
            last_accessed_ms: 1_000,
            access_count: 0,
            superseded_by: None,
            token_estimate: MemoryRecord::estimate_tokens(
                "Avoid let-chains so MSRV 1.85 builds cleanly.",
            ),
        };
        record.validate()?;
        assert!(record.matches_path(Some("crates\\editor_core\\src\\rope\\buffer.rs")));
        assert!(!record.matches_path(Some("crates/llm_router/src/lib.rs")));
        assert!(record.effective_rank(1_000, 3_600_000) > 1.0);
        Ok(())
    }
}
