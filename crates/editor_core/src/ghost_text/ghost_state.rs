//! Module `editor_core::ghost_text::ghost_state`.
//!
//! Domain responsibility: deterministic state machine managing inline ghost-text
//! completion requests, stale version filtering, carousel cycling, partial
//! acceptance, and dismissal without UI flicker.

use crate::error::{EditorCoreError, Result};
use crate::ghost_text::suggestion::GhostSuggestion;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Lifecycle phase of the editor's inline completion overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GhostPhase {
    Idle,
    Pending,
    Visible,
}

/// Snapshot describing the active ghost-text overlay for GPU rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostViewState {
    pub phase: GhostPhase,
    pub active_request_id: Option<u64>,
    pub active_suggestion: Option<GhostSuggestion>,
    pub candidate_index: usize,
    pub candidate_count: usize,
}

/// Manages async inline completion lifecycles synchronized to buffer versions.
#[derive(Debug, Clone)]
pub struct GhostStateMachine {
    phase: GhostPhase,
    current_doc_version: u64,
    pending_request_id: Option<u64>,
    next_request_id: u64,
    candidates: Vec<GhostSuggestion>,
    active_index: usize,
}

impl Default for GhostStateMachine {
    fn default() -> Self {
        Self::new(0)
    }
}

impl GhostStateMachine {
    /// Initializes a state machine at `doc_version`.
    #[must_use]
    pub fn new(doc_version: u64) -> Self {
        Self {
            phase: GhostPhase::Idle,
            current_doc_version: doc_version,
            pending_request_id: None,
            next_request_id: 1,
            candidates: Vec::new(),
            active_index: 0,
        }
    }

    /// Starts a new completion request tied to the current document version.
    #[must_use]
    pub fn begin_request(&mut self) -> u64 {
        let req_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        self.phase = GhostPhase::Pending;
        self.pending_request_id = Some(req_id);
        self.candidates.clear();
        self.active_index = 0;
        debug!(
            target: "editor_core",
            req_id,
            doc_version = self.current_doc_version,
            "started ghost completion request"
        );
        req_id
    }

    /// Resolves a previously issued request, ignoring stale or superseded responses.
    pub fn fulfill_request(
        &mut self,
        request_id: u64,
        candidates: Vec<GhostSuggestion>,
    ) -> Result<bool> {
        if self.pending_request_id != Some(request_id) {
            return Ok(false);
        }

        let matching: Vec<GhostSuggestion> = candidates
            .into_iter()
            .filter(|c| c.doc_version == self.current_doc_version && !c.text.is_empty())
            .collect();

        if matching.is_empty() {
            self.phase = GhostPhase::Idle;
            self.pending_request_id = None;
            self.candidates.clear();
            self.active_index = 0;
            return Ok(false);
        }

        self.candidates = matching;
        self.active_index = 0;
        self.phase = GhostPhase::Visible;
        self.pending_request_id = None;
        Ok(true)
    }

    /// Notifies the state machine that the user typed text or edited the buffer.
    pub fn on_buffer_typed(&mut self, new_doc_version: u64, typed_suffix: Option<&str>) {
        self.current_doc_version = new_doc_version;
        if self.phase != GhostPhase::Visible {
            self.pending_request_id = None;
            self.phase = GhostPhase::Idle;
            return;
        }

        if let Some(typed) = typed_suffix {
            if !typed.is_empty() {
                if let Some(active) = self.candidates.get(self.active_index) {
                    if let Some(advanced) = active.advance_typed(typed, new_doc_version) {
                        self.candidates = vec![advanced];
                        self.active_index = 0;
                        return;
                    }
                }
            }
        }

        self.dismiss();
    }

    /// Cycles forward through available completion alternatives when visible.
    pub fn cycle_next(&mut self) -> Result<()> {
        if self.candidates.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "cannot cycle ghost completion when none are visible".to_owned(),
            ));
        }
        self.active_index = (self.active_index + 1) % self.candidates.len();
        Ok(())
    }

    /// Cycles backward through available completion alternatives when visible.
    pub fn cycle_prev(&mut self) -> Result<()> {
        if self.candidates.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "cannot cycle ghost completion when none are visible".to_owned(),
            ));
        }
        if self.active_index == 0 {
            self.active_index = self.candidates.len() - 1;
        } else {
            self.active_index -= 1;
        }
        Ok(())
    }

    /// Accepts the active suggestion completely and resets state to [`GhostPhase::Idle`].
    pub fn accept_all(&mut self) -> Option<String> {
        let active = self.candidates.get(self.active_index)?.text.clone();
        self.dismiss();
        Some(active)
    }

    /// Accepts only the next word from the visible suggestion and retains the remainder.
    pub fn accept_next_word(&mut self, new_doc_version: u64) -> Option<String> {
        self.current_doc_version = new_doc_version;
        let active = self.candidates.get(self.active_index)?.clone();
        let accepted = active.accept_next_word(new_doc_version);
        match accepted.remaining {
            Some(rem) => {
                self.candidates = vec![rem];
                self.active_index = 0;
                self.phase = GhostPhase::Visible;
            }
            None => {
                self.dismiss();
            }
        }
        Some(accepted.accepted_text)
    }

    /// Clears any pending request or active suggestion.
    pub fn dismiss(&mut self) {
        self.phase = GhostPhase::Idle;
        self.pending_request_id = None;
        self.candidates.clear();
        self.active_index = 0;
    }

    /// Returns an immutable render snapshot.
    #[must_use]
    pub fn view(&self) -> GhostViewState {
        GhostViewState {
            phase: self.phase,
            active_request_id: self.pending_request_id,
            active_suggestion: self.candidates.get(self.active_index).cloned(),
            candidate_index: self.active_index,
            candidate_count: self.candidates.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ghost_text::suggestion::SuggestionSource;

    fn suggestion(id: u64, ver: u64, text: &str) -> Result<GhostSuggestion> {
        GhostSuggestion::new(id, ver, 10, text, SuggestionSource::LocalFim, "qwen", 18)
    }

    #[test]
    fn ignores_stale_requests_and_supports_typing_advance_and_cycling() -> Result<()> {
        let mut fsm = GhostStateMachine::new(5);
        let stale_id = fsm.begin_request();
        let active_id = fsm.begin_request();

        assert!(!fsm.fulfill_request(stale_id, vec![suggestion(1, 5, "foo")?])?);
        assert!(fsm.fulfill_request(
            active_id,
            vec![
                suggestion(2, 5, "println!(\"hi\");")?,
                suggestion(3, 5, "eprintln!(\"hi\");")?,
            ],
        )?);
        assert_eq!(fsm.view().phase, GhostPhase::Visible);

        fsm.cycle_next()?;
        assert_eq!(
            fsm.view().active_suggestion.as_ref().map(|s| s.id),
            Some(3)
        );

        fsm.on_buffer_typed(6, Some("eprint"));
        assert_eq!(
            fsm.view().active_suggestion.as_ref().map(|s| s.text.as_str()),
            Some("ln!(\"hi\");")
        );

        let chunk = fsm.accept_next_word(7);
        assert_eq!(chunk.as_deref(), Some("ln"));
        assert_eq!(fsm.view().phase, GhostPhase::Visible);
        Ok(())
    }

    #[test]
    fn drops_outdated_version_candidates() -> Result<()> {
        let mut fsm = GhostStateMachine::new(10);
        let id = fsm.begin_request();
        fsm.on_buffer_typed(11, None);
        assert!(!fsm.fulfill_request(id, vec![suggestion(1, 10, "stale")?])?);
        assert_eq!(fsm.view().phase, GhostPhase::Idle);
        Ok(())
    }
}
