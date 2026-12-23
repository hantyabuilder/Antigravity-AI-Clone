//! Module `gpui_shell::mission_control::mission_control_types`.
//!
//! Domain responsibility: Mission Control dashboard filter predicates, timeline
//! event feeds, active specialist-agent lane status, token/cache cost metrics,
//! and bounded UI render snapshots.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

use super::mission_control_state::{MissionPhase, MissionProgress};

/// UI filter applied to task cards, timeline entries, and review comments.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MissionFilter {
    pub phase_filter: Option<MissionPhase>,
    pub search_text: String,
    pub only_unresolved_comments: bool,
    pub only_pending_approvals: bool,
}

impl MissionFilter {
    /// Returns `true` when `text` matches `search_text` case-insensitively (or when empty).
    #[must_use]
    pub fn matches_query(&self, text: &str) -> bool {
        let query = self.search_text.trim();
        if query.is_empty() {
            return true;
        }
        text.to_ascii_lowercase()
            .contains(&query.to_ascii_lowercase())
    }
}

/// Chronological event kind displayed in the Mission Control execution feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionTimelineKind {
    PlanGenerated,
    TaskDispatched,
    ToolInvoked,
    ArtifactUpdated,
    VerificationFailed,
    VerificationPassed,
    ApprovalRequested,
    ApprovalResolved,
}

/// Immutable timeline entry rendered inside the Mission Control stream pane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionTimelineEvent {
    pub event_id: u64,
    pub timestamp_ms: u64,
    pub kind: MissionTimelineKind,
    pub task_id: Option<String>,
    pub actor: String,
    pub summary: String,
}

/// Live lane occupancy summary for one specialist sub-agent slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentLaneStatus {
    pub agent_id: String,
    pub role: String,
    pub active_task_id: Option<String>,
    pub model_id: String,
    pub tokens_used: u64,
    pub idle: bool,
}

/// Aggregate token consumption and prompt-cache efficiency displayed in the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MissionCostBreakdown {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_tokens: u64,
    pub estimated_usd_cents: u64,
}

impl MissionCostBreakdown {
    /// Total prompt + completion tokens processed.
    #[must_use]
    pub const fn total_tokens(&self) -> u64 {
        self.input_tokens.saturating_add(self.output_tokens)
    }

    /// Fraction `[0.0, 1.0]` of input tokens served from KV / provider prompt cache.
    #[must_use]
    pub fn cache_hit_ratio(&self) -> f64 {
        if self.input_tokens == 0 {
            return 0.0;
        }
        let clamped_cached = self.cached_tokens.min(self.input_tokens);
        (clamped_cached as f64) / (self.input_tokens as f64)
    }
}

/// Self-contained immutable view model passed to GPUI shell rendering passes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionUiSnapshot {
    pub mission_id: String,
    pub phase: MissionPhase,
    pub progress: MissionProgress,
    pub lanes: Vec<AgentLaneStatus>,
    pub recent_events: Vec<MissionTimelineEvent>,
    pub cost: MissionCostBreakdown,
}

impl MissionUiSnapshot {
    /// Validates required identifiers and non-contradictory progress counts.
    pub fn validate(&self) -> Result<()> {
        if self.mission_id.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "mission UI snapshot mission_id cannot be empty".to_owned(),
            ));
        }
        if self.progress.completed_tasks > self.progress.total_tasks {
            return Err(GpuiShellError::InvalidState(
                "completed_tasks cannot exceed total_tasks".to_owned(),
            ));
        }
        Ok(())
    }

    /// Appends a timeline event while retaining at most `max_events` recent entries.
    pub fn push_event(&mut self, event: MissionTimelineEvent, max_events: usize) {
        if max_events == 0 {
            return;
        }
        self.recent_events.push(event);
        if self.recent_events.len() > max_events {
            let excess = self.recent_events.len() - max_events;
            self.recent_events.drain(..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cost_breakdown_and_cache_ratio() {
        let cost = MissionCostBreakdown {
            input_tokens: 10_000,
            output_tokens: 1_250,
            cached_tokens: 7_500,
            estimated_usd_cents: 18,
        };
        assert_eq!(cost.total_tokens(), 11_250);
        assert!((cost.cache_hit_ratio() - 0.75).abs() < f64::EPSILON);
    }

    #[test]
    fn validates_snapshot_and_bounds_timeline_events() -> Result<()> {
        let mut snap = MissionUiSnapshot {
            mission_id: "mission-7".to_owned(),
            phase: MissionPhase::Executing,
            progress: MissionProgress {
                total_tasks: 5,
                completed_tasks: 2,
                running_tasks: 1,
                failed_tasks: 0,
                unresolved_comments: 1,
            },
            lanes: Vec::new(),
            recent_events: Vec::new(),
            cost: MissionCostBreakdown::default(),
        };
        snap.validate()?;

        for id in 1..=5 {
            snap.push_event(
                MissionTimelineEvent {
                    event_id: id,
                    timestamp_ms: id * 100,
                    kind: MissionTimelineKind::TaskDispatched,
                    task_id: Some(format!("t{id}")),
                    actor: "coder".to_owned(),
                    summary: "step".to_owned(),
                },
                3,
            );
        }
        assert_eq!(snap.recent_events.len(), 3);
        assert_eq!(snap.recent_events[0].event_id, 3);
        assert!(MissionFilter::default().matches_query("anything"));
        Ok(())
    }
}
