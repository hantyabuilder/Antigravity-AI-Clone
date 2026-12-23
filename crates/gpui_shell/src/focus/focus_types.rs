//! Module `gpui_shell::focus::focus_types`.
//!
//! Domain responsibility: directional focus navigation deltas, focus-change
//! event payloads, and scope-ring filtering rules for [`crate::focus::focus_engine`].

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::focus::focus_engine::FocusId;

/// Direction requested during keyboard or controller focus movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FocusDirection {
    Next,
    Previous,
    Parent,
    FirstChild,
}

/// Snapshot event emitted whenever keyboard focus transfers between nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusTransitionEvent {
    pub previous: Option<FocusId>,
    pub current: Option<FocusId>,
    pub active_scope: Option<String>,
    pub trapped_root: Option<FocusId>,
}

/// Policy configuring Tab traversal behavior and focus-restore guards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusPolicy {
    pub wrap_around_ring: bool,
    pub restore_previous_on_trap_pop: bool,
    pub max_trap_depth: usize,
    pub skip_hidden_scopes: Vec<String>,
}

impl Default for FocusPolicy {
    fn default() -> Self {
        Self {
            wrap_around_ring: true,
            restore_previous_on_trap_pop: true,
            max_trap_depth: 8,
            skip_hidden_scopes: vec!["background_worker".to_owned()],
        }
    }
}

impl FocusPolicy {
    /// Validates focus trap nesting bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_trap_depth == 0 || self.max_trap_depth > 32 {
            return Err(GpuiShellError::InvalidState(
                "focus max_trap_depth must be within 1..=32".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` if `scope` should participate in keyboard Tab traversal.
    #[must_use]
    pub fn is_scope_traversable(&self, scope: &str) -> bool {
        !self.skip_hidden_scopes.iter().any(|s| s == scope)
    }
}

/// Steps circularly along a non-empty ordered slice of [`FocusId`]s.
#[must_use]
pub fn step_focus_ring(
    ring: &[FocusId],
    current: Option<FocusId>,
    direction: FocusDirection,
    wrap: bool,
) -> Option<FocusId> {
    if ring.is_empty() {
        return None;
    }
    let idx = match current.and_then(|c| ring.iter().position(|&id| id == c)) {
        Some(pos) => pos,
        None => {
            return match direction {
                FocusDirection::Previous => ring.last().copied(),
                _ => ring.first().copied(),
            };
        }
    };

    match direction {
        FocusDirection::Next | FocusDirection::FirstChild => {
            if idx + 1 < ring.len() {
                Some(ring[idx + 1])
            } else if wrap {
                Some(ring[0])
            } else {
                Some(ring[idx])
            }
        }
        FocusDirection::Previous | FocusDirection::Parent => {
            if idx > 0 {
                Some(ring[idx - 1])
            } else if wrap {
                ring.last().copied()
            } else {
                Some(ring[idx])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_focus_ring_with_wrap_and_validates_policy() -> Result<()> {
        let policy = FocusPolicy::default();
        policy.validate()?;
        assert!(!policy.is_scope_traversable("background_worker"));
        assert!(policy.is_scope_traversable("editor"));

        let ring = [FocusId(1), FocusId(2), FocusId(3)];
        assert_eq!(
            step_focus_ring(&ring, Some(FocusId(3)), FocusDirection::Next, true),
            Some(FocusId(1))
        );
        assert_eq!(
            step_focus_ring(&ring, Some(FocusId(1)), FocusDirection::Previous, true),
            Some(FocusId(3))
        );
        Ok(())
    }
}
