//! Module `gpui_shell::focus::focus_state`.
//!
//! Domain responsibility: active focus holder, focus-trap modal stack, and bounded
//! focus-restore breadcrumb history for keyboard accessibility.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::focus::focus_config::FocusConfig;
use crate::focus::focus_engine::FocusId;

/// Runtime keyboard focus state tracking active node, trap stack, and history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusState {
    pub active_node: Option<FocusId>,
    pub modal_trap_stack: Vec<FocusId>,
    pub history: Vec<FocusId>,
    pub max_history_len: usize,
}

impl FocusState {
    /// Initializes focus state honoring `config.policy`.
    pub fn from_config(config: &FocusConfig) -> Result<Self> {
        let max_history_len = config.policy.restore_history_depth.max(1);
        Ok(Self {
            active_node: None,
            modal_trap_stack: Vec::new(),
            history: Vec::new(),
            max_history_len,
        })
    }

    /// Moves focus to `target`, recording the previous focused node in bounded history.
    pub fn focus_node(&mut self, target: FocusId) {
        if self.active_node == Some(target) {
            return;
        }
        if let Some(prev) = self.active_node {
            self.history.push(prev);
            if self.history.len() > self.max_history_len {
                let overflow = self.history.len() - self.max_history_len;
                self.history.drain(0..overflow);
            }
        }
        self.active_node = Some(target);
    }

    /// Pushes a modal focus trap (command palette, confirmation dialog) respecting max depth.
    pub fn push_modal_trap(&mut self, config: &FocusConfig, modal_root: FocusId) -> Result<()> {
        if self.modal_trap_stack.len() >= config.policy.max_modal_trap_depth {
            return Err(GpuiShellError::InvalidState(
                "maximum modal focus trap depth exceeded".to_owned(),
            ));
        }
        self.modal_trap_stack.push(modal_root);
        self.focus_node(modal_root);
        Ok(())
    }

    /// Pops the top modal trap and restores focus to the most recent prior node.
    pub fn pop_modal_trap(&mut self) -> Option<FocusId> {
        self.modal_trap_stack.pop()?;
        let restored = self.history.pop();
        self.active_node = restored;
        restored
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_trap_push_and_pop_restores_previous_focus() {
        let cfg = FocusConfig::default();
        let mut st = FocusState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.focus_node(FocusId(10));
            assert!(state.push_modal_trap(&cfg, FocusId(99)).is_ok());
            assert_eq!(state.active_node, Some(FocusId(99)));
            assert_eq!(state.pop_modal_trap(), Some(FocusId(10)));
            assert_eq!(state.active_node, Some(FocusId(10)));
        }
    }
}
