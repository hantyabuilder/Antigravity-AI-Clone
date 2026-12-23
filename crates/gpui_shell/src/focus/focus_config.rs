//! Module `gpui_shell::focus::focus_config`.
//!
//! Domain responsibility: workspace keyboard focus navigation policies, modal
//! trap limits, and auto-focus rules across panes, command palettes, and modals.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::focus::focus_types::FocusPolicy;

/// Focus-ring styling and pane focus-transition configuration for `gpui_shell`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusConfig {
    pub policy: FocusPolicy,
    pub focus_on_pane_hover: bool,
    pub show_keyboard_focus_ring: bool,
    pub return_focus_to_editor_on_escape: bool,
}

impl Default for FocusConfig {
    fn default() -> Self {
        Self {
            policy: FocusPolicy::default(),
            focus_on_pane_hover: false,
            show_keyboard_focus_ring: true,
            return_focus_to_editor_on_escape: true,
        }
    }
}

impl FocusConfig {
    /// Validates nested [`FocusPolicy`] constraints.
    pub fn validate(&self) -> Result<()> {
        self.policy.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_focus_config_policy_bounds() -> Result<()> {
        FocusConfig::default().validate()?;
        let bad = FocusConfig {
            policy: FocusPolicy {
                max_trap_depth: 0,
                ..FocusPolicy::default()
            },
            ..FocusConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
