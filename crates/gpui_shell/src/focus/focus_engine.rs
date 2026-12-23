//! Focus ring traversal, modal focus traps, and action bubbling paths for GPU UI trees.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Stable node handle identifying a focusable UI element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FocusId(pub u64);

/// Metadata registered for each element participating in keyboard focus routing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusNode {
    pub id: FocusId,
    /// Action scope label used by keybinding resolution (e.g. `"editor"`, `"modal"`).
    pub scope: String,
    pub parent: Option<FocusId>,
    pub focusable: bool,
    pub tab_index: i32,
}

/// Active focus trap restricting Tab traversal to descendants of `root_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FocusTrap {
    root_id: FocusId,
    restore_to: Option<FocusId>,
}

/// Manages keyboard focus assignment, Tab ordering, modal traps, and bubbling chains.
#[derive(Debug, Clone, Default)]
pub struct FocusEngine {
    nodes: BTreeMap<FocusId, FocusNode>,
    focused: Option<FocusId>,
    traps: Vec<FocusTrap>,
}

impl FocusEngine {
    /// Creates an empty focus registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces a node in the focus tree.
    pub fn register(&mut self, node: FocusNode) {
        self.nodes.insert(node.id, node);
    }

    /// Unmounts a node and shifts focus to a valid ancestor or remaining focusable node.
    pub fn unregister(&mut self, id: FocusId) {
        let parent = self.nodes.remove(&id).and_then(|n| n.parent);
        self.traps.retain(|trap| trap.root_id != id);
        if self.focused == Some(id) {
            self.focused = parent.filter(|p| self.nodes.contains_key(p));
        }
    }

    /// Moves focus directly to `id`, honoring active modal focus traps.
    pub fn focus(&mut self, id: FocusId) -> Result<()> {
        let node = self.nodes.get(&id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("focus node {} not registered", id.0))
        })?;
        if !node.focusable {
            return Err(GpuiShellError::InvalidState(format!(
                "focus node {} is not focusable",
                id.0
            )));
        }
        if let Some(trap) = self.traps.last() {
            if !self.is_descendant_or_self(id, trap.root_id) {
                return Err(GpuiShellError::InvalidState(format!(
                    "focus node {} blocked by active focus trap {}",
                    id.0, trap.root_id.0
                )));
            }
        }
        self.focused = Some(id);
        debug!(target: "gpui_shell", node = id.0, scope = %node.scope, "focus moved");
        Ok(())
    }

    /// Pushes a modal focus trap rooted at `root_id`, remembering prior focus for restore.
    pub fn push_trap(&mut self, root_id: FocusId) -> Result<()> {
        if !self.nodes.contains_key(&root_id) {
            return Err(GpuiShellError::NotFound(format!(
                "trap root {} not registered",
                root_id.0
            )));
        }
        let restore_to = self.focused;
        self.traps.push(FocusTrap {
            root_id,
            restore_to,
        });
        let ring = self.active_ring();
        if let Some(&first) = ring.first() {
            self.focused = Some(first);
        }
        Ok(())
    }

    /// Pops the top focus trap and restores the previously focused element if still mounted.
    pub fn pop_trap(&mut self) -> Option<FocusId> {
        let popped = self.traps.pop()?;
        if let Some(prev) = popped.restore_to {
            if self.nodes.contains_key(&prev) {
                self.focused = Some(prev);
            }
        }
        self.focused
    }

    /// Advances focus forward through the active tab ring, wrapping around.
    pub fn focus_next(&mut self) -> Option<FocusId> {
        self.step_ring(true)
    }

    /// Moves focus backward through the active tab ring, wrapping around.
    pub fn focus_prev(&mut self) -> Option<FocusId> {
        self.step_ring(false)
    }

    /// Returns the currently focused node ID.
    #[must_use]
    pub fn focused(&self) -> Option<FocusId> {
        self.focused
    }

    /// Builds the action bubbling chain from the focused node up to its root ancestor.
    #[must_use]
    pub fn bubbling_path(&self) -> Vec<&FocusNode> {
        let mut chain = Vec::new();
        let mut cursor = self.focused;
        let mut remaining = self.nodes.len();
        while let Some(id) = cursor {
            if remaining == 0 {
                break;
            }
            remaining -= 1;
            let Some(node) = self.nodes.get(&id) else {
                break;
            };
            chain.push(node);
            cursor = node.parent;
        }
        chain
    }

    fn step_ring(&mut self, forward: bool) -> Option<FocusId> {
        let ring = self.active_ring();
        if ring.is_empty() {
            return None;
        }
        let next_idx = match self.focused.and_then(|cur| ring.iter().position(|&id| id == cur)) {
            Some(pos) if forward => (pos + 1) % ring.len(),
            Some(pos) => (pos + ring.len() - 1) % ring.len(),
            None if forward => 0,
            None => ring.len() - 1,
        };
        let next = ring[next_idx];
        self.focused = Some(next);
        Some(next)
    }

    fn active_ring(&self) -> Vec<FocusId> {
        let trap_root = self.traps.last().map(|t| t.root_id);
        let mut candidates: Vec<&FocusNode> = self
            .nodes
            .values()
            .filter(|n| n.focusable && n.tab_index >= 0)
            .filter(|n| match trap_root {
                Some(root) => self.is_descendant_or_self(n.id, root),
                None => true,
            })
            .collect();
        candidates.sort_by_key(|n| (n.tab_index, n.id));
        candidates.into_iter().map(|n| n.id).collect()
    }

    fn is_descendant_or_self(&self, id: FocusId, ancestor: FocusId) -> bool {
        let mut cursor = Some(id);
        let mut remaining = self.nodes.len();
        while let Some(cur) = cursor {
            if cur == ancestor {
                return true;
            }
            if remaining == 0 {
                return false;
            }
            remaining -= 1;
            cursor = self.nodes.get(&cur).and_then(|n| n.parent);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: u64, scope: &str, parent: Option<u64>, focusable: bool, tab: i32) -> FocusNode {
        FocusNode {
            id: FocusId(id),
            scope: scope.to_owned(),
            parent: parent.map(FocusId),
            focusable,
            tab_index: tab,
        }
    }

    #[test]
    fn cycles_tab_ring_enforces_modal_trap_and_bubbles_actions() -> Result<()> {
        let mut focus = FocusEngine::new();
        focus.register(node(1, "window", None, false, -1));
        focus.register(node(2, "editor", Some(1), true, 1));
        focus.register(node(3, "terminal", Some(1), true, 2));
        focus.register(node(10, "modal", Some(1), false, -1));
        focus.register(node(11, "modal_input", Some(10), true, 0));

        focus.focus(FocusId(2))?;
        let scopes: Vec<&str> = focus.bubbling_path().iter().map(|n| n.scope.as_str()).collect();
        assert_eq!(scopes, vec!["editor", "window"]);

        focus.push_trap(FocusId(10))?;
        assert_eq!(focus.focused(), Some(FocusId(11)));
        assert!(focus.focus(FocusId(2)).is_err());
        assert_eq!(focus.focus_next(), Some(FocusId(11)));

        assert_eq!(focus.pop_trap(), Some(FocusId(2)));
        assert_eq!(focus.focus_next(), Some(FocusId(3)));
        Ok(())
    }
}
