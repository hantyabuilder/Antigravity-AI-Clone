//! Module `lsp_client::navigation::navigation_types`.
//!
//! Domain responsibility: cross-file jump history stack (back/forward navigation),
//! navigation query filters, and workspace-relative target presentation hints.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};
use crate::navigation::navigation_engine::{LspPosition, NavigationKind, NavigationTarget};

/// Single breadcrumb entry stored in the editor's jump-back / jump-forward stack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JumpLocation {
    pub uri: String,
    pub position: LspPosition,
    pub kind: NavigationKind,
    pub symbol_label: Option<String>,
}

/// Bounded browser-style navigation history supporting back/forward cursor jumps.
#[derive(Debug, Clone)]
pub struct NavigationHistory {
    max_entries: usize,
    back: VecDeque<JumpLocation>,
    forward: Vec<JumpLocation>,
}

impl Default for NavigationHistory {
    fn default() -> Self {
        Self {
            max_entries: 128,
            back: VecDeque::new(),
            forward: Vec::new(),
        }
    }
}

impl NavigationHistory {
    /// Creates a jump history stack capped at `max_entries`.
    pub fn new(max_entries: usize) -> Result<Self> {
        if max_entries == 0 {
            return Err(LspClientError::InvalidState(
                "NavigationHistory max_entries must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            max_entries,
            back: VecDeque::new(),
            forward: Vec::new(),
        })
    }

    /// Pushes a new location onto the history stack and clears the forward stack.
    pub fn record_jump(&mut self, loc: JumpLocation) {
        if self.back.back() == Some(&loc) {
            return;
        }
        if self.back.len() >= self.max_entries {
            self.back.pop_front();
        }
        self.back.push_back(loc);
        self.forward.clear();
    }

    /// Steps backward from `current` and returns the previous [`JumpLocation`], if any.
    pub fn go_back(&mut self, current: JumpLocation) -> Option<JumpLocation> {
        let prev = self.back.pop_back()?;
        self.forward.push(current);
        Some(prev)
    }

    /// Steps forward from `current` and returns the next [`JumpLocation`], if any.
    pub fn go_forward(&mut self, current: JumpLocation) -> Option<JumpLocation> {
        let next = self.forward.pop()?;
        if self.back.len() >= self.max_entries {
            self.back.pop_front();
        }
        self.back.push_back(current);
        Some(next)
    }

    /// Number of recorded backward jump steps.
    #[must_use]
    pub fn back_len(&self) -> usize {
        self.back.len()
    }
}

/// Groups a list of [`NavigationTarget`] entries by document URI for peek-list UI rendering.
#[must_use]
pub fn group_targets_by_uri(targets: &[NavigationTarget]) -> Vec<(String, Vec<NavigationTarget>)> {
    let mut grouped: Vec<(String, Vec<NavigationTarget>)> = Vec::new();
    for target in targets {
        if let Some((_, list)) = grouped.iter_mut().find(|(u, _)| u == &target.uri) {
            list.push(target.clone());
        } else {
            grouped.push((target.uri.clone(), vec![target.clone()]));
        }
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_back_and_forward_jump_navigation() -> Result<()> {
        let mut hist = NavigationHistory::new(8)?;
        let a = JumpLocation {
            uri: "file:///a.rs".to_owned(),
            position: LspPosition { line: 4, character: 2 },
            kind: NavigationKind::Definition,
            symbol_label: Some("foo".to_owned()),
        };
        let b = JumpLocation {
            uri: "file:///b.rs".to_owned(),
            position: LspPosition { line: 10, character: 0 },
            kind: NavigationKind::References,
            symbol_label: Some("bar".to_owned()),
        };

        hist.record_jump(a.clone());
        let popped = hist
            .go_back(b.clone())
            .ok_or_else(|| LspClientError::NotFound("expected back location".to_owned()))?;
        assert_eq!(popped, a);

        let fwd = hist
            .go_forward(a)
            .ok_or_else(|| LspClientError::NotFound("expected forward location".to_owned()))?;
        assert_eq!(fwd, b);
        Ok(())
    }
}
