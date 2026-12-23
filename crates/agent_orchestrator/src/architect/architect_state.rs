//! Module `agent_orchestrator::architect::architect_state`.
//!
//! Domain responsibility: Architect specialist session state tracking blueprint
//! drafts, verified architectural invariants, cross-crate ADRs, and cycle checks.

use serde::{Deserialize, Serialize};

use crate::architect::architect_config::ArchitectConfig;
use crate::error::{AgentOrchestratorError, Result};

/// Phase of an Architect design-and-verification pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitectPhase {
    #[default]
    GatheringContext,
    DraftingBlueprint,
    ValidatingBoundaries,
    Approved,
    Rejected,
}

/// Mutable runtime state held during an Architect design iteration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectState {
    pub phase: ArchitectPhase,
    pub modules_proposed: usize,
    pub invariants_recorded: usize,
    pub adrs_authored: usize,
    pub cycle_detected: bool,
    pub max_modules: usize,
    pub max_invariants: usize,
}

impl ArchitectState {
    /// Creates initial Architect state bounded by `config`.
    pub fn from_config(config: &ArchitectConfig) -> Result<Self> {
        if config.max_modules_per_blueprint == 0 || config.max_invariants == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "architect blueprint module and invariant caps must be >= 1".to_owned(),
            ));
        }

        Ok(Self {
            phase: ArchitectPhase::GatheringContext,
            modules_proposed: 0,
            invariants_recorded: 0,
            adrs_authored: 0,
            cycle_detected: false,
            max_modules: config.max_modules_per_blueprint,
            max_invariants: config.max_invariants,
        })
    }

    /// Records a proposed module inside the active blueprint draft, validating capacity.
    pub fn add_proposed_module(&mut self) -> Result<()> {
        if self.modules_proposed >= self.max_modules {
            return Err(AgentOrchestratorError::InvalidState(
                "blueprint module count exceeds ArchitectConfig::max_modules_per_blueprint"
                    .to_owned(),
            ));
        }
        self.modules_proposed = self.modules_proposed.saturating_add(1);
        self.phase = ArchitectPhase::DraftingBlueprint;
        Ok(())
    }

    /// Finalizes boundary validation under `forbid_dependency_cycles`.
    pub fn complete_validation(&mut self, cycle_found: bool, forbid_cycles: bool) -> bool {
        self.cycle_detected = cycle_found;
        if cycle_found && forbid_cycles {
            self.phase = ArchitectPhase::Rejected;
            false
        } else {
            self.phase = ArchitectPhase::Approved;
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_cycle_rejects_blueprint_when_forbidden() {
        let cfg = ArchitectConfig::default();
        let mut st = ArchitectState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.add_proposed_module().is_ok());
            assert!(!state.complete_validation(true, cfg.forbid_dependency_cycles));
            assert_eq!(state.phase, ArchitectPhase::Rejected);
        }
    }
}
