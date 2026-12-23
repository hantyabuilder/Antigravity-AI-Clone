//! Validated browser action planner and execution journal for headless/headed QA agents.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{BrowserSubagentError, Result};

/// Declarative browser interaction command emitted by a browser sub-agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BrowserAction {
    Navigate { url: String },
    Click { target_ref: String },
    TypeText { target_ref: String, text: String, clear_first: bool },
    Hover { target_ref: String },
    Scroll { delta_x: f64, delta_y: f64 },
    PressKey { key: String },
    WaitForSelector { selector: String, timeout_ms: u64 },
}

/// Safety constraints applied before dispatching browser interactions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActionPolicy {
    pub max_wait_ms: u64,
    pub max_scroll_px: f64,
    pub allow_http: bool,
}

impl Default for ActionPolicy {
    fn default() -> Self {
        Self {
            max_wait_ms: 30_000,
            max_scroll_px: 10_000.0,
            allow_http: true,
        }
    }
}

/// Journal entry recording a validated browser action and its execution outcome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionJournalEntry {
    pub step_index: usize,
    pub action: BrowserAction,
    pub succeeded: bool,
    pub note: String,
}

/// Validates and records browser interaction steps before dispatching over CDP.
#[derive(Debug, Clone)]
pub struct ActionsEngine {
    policy: ActionPolicy,
    journal: Vec<ActionJournalEntry>,
}

impl ActionsEngine {
    /// Constructs a new [`ActionsEngine`] enforcing `policy`.
    #[must_use]
    pub fn new(policy: ActionPolicy) -> Self {
        Self {
            policy,
            journal: Vec::new(),
        }
    }

    /// Validates an action against scheme, ref-tag, scroll, and timeout invariants.
    pub fn validate(&self, action: &BrowserAction) -> Result<()> {
        match action {
            BrowserAction::Navigate { url } => {
                let lower = url.trim().to_lowercase();
                let allowed_scheme = lower.starts_with("https://")
                    || (self.policy.allow_http && lower.starts_with("http://"));
                if !allowed_scheme {
                    return Err(BrowserSubagentError::Protocol(format!(
                        "blocked disallowed navigation URL scheme: '{url}'"
                    )));
                }
                Ok(())
            }
            BrowserAction::Click { target_ref }
            | BrowserAction::Hover { target_ref }
            | BrowserAction::TypeText { target_ref, .. } => validate_ref(target_ref),
            BrowserAction::Scroll { delta_x, delta_y } => {
                if !delta_x.is_finite()
                    || !delta_y.is_finite()
                    || delta_x.abs() > self.policy.max_scroll_px
                    || delta_y.abs() > self.policy.max_scroll_px
                {
                    return Err(BrowserSubagentError::InvalidState(format!(
                        "scroll delta ({delta_x}, {delta_y}) exceeds policy limit {}",
                        self.policy.max_scroll_px
                    )));
                }
                Ok(())
            }
            BrowserAction::PressKey { key } => {
                if key.trim().is_empty() {
                    return Err(BrowserSubagentError::InvalidState(
                        "key name cannot be empty".to_owned(),
                    ));
                }
                Ok(())
            }
            BrowserAction::WaitForSelector {
                selector,
                timeout_ms,
            } => {
                if selector.trim().is_empty() {
                    return Err(BrowserSubagentError::InvalidState(
                        "CSS selector cannot be empty".to_owned(),
                    ));
                }
                if *timeout_ms == 0 || *timeout_ms > self.policy.max_wait_ms {
                    return Err(BrowserSubagentError::InvalidState(format!(
                        "wait timeout {timeout_ms}ms outside 1..={}ms",
                        self.policy.max_wait_ms
                    )));
                }
                Ok(())
            }
        }
    }

    /// Records the result of executing a validated action step.
    pub fn record_step(
        &mut self,
        action: BrowserAction,
        succeeded: bool,
        note: impl Into<String>,
    ) -> Result<usize> {
        self.validate(&action)?;
        let step_index = self.journal.len();
        self.journal.push(ActionJournalEntry {
            step_index,
            action,
            succeeded,
            note: note.into(),
        });
        debug!(target: "browser_subagent", step_index, succeeded, "recorded browser action step");
        Ok(step_index)
    }

    /// Returns the recorded action journal.
    #[must_use]
    pub fn journal(&self) -> &[ActionJournalEntry] {
        &self.journal
    }
}

fn validate_ref(target_ref: &str) -> Result<()> {
    let trimmed = target_ref.trim();
    if let Some(digits) = trimmed.strip_prefix("@e") {
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(());
        }
    }
    Err(BrowserSubagentError::InvalidState(format!(
        "invalid accessibility element reference '{target_ref}', expected '@e<digits>'"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_url_scheme_ref_tags_and_scroll_bounds() -> Result<()> {
        let mut engine = ActionsEngine::new(ActionPolicy::default());
        assert!(engine
            .validate(&BrowserAction::Navigate {
                url: "javascript:alert(1)".to_owned(),
            })
            .is_err());
        assert!(engine
            .validate(&BrowserAction::Click {
                target_ref: "button".to_owned(),
            })
            .is_err());
        assert!(engine
            .validate(&BrowserAction::Scroll {
                delta_x: 0.0,
                delta_y: 99_999.0,
            })
            .is_err());

        engine.record_step(
            BrowserAction::Navigate {
                url: "http://localhost:3000".to_owned(),
            },
            true,
            "loaded",
        )?;
        engine.record_step(
            BrowserAction::Click {
                target_ref: "@e2".to_owned(),
            },
            true,
            "clicked sign in",
        )?;
        assert_eq!(engine.journal().len(), 2);
        Ok(())
    }
}
