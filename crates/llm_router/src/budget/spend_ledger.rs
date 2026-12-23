//! Module `llm_router::budget::spend_ledger`.
//!
//! Domain responsibility: append-only micro-USD spend ledger supporting
//! per-provider/session aggregation, soft-warning and hard-cap budget checks,
//! rolling-window totals, and JSON persistence.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Single settled LLM cost record recorded in [`SpendLedger`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpendEntry {
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub session_id: String,
    pub provider: String,
    pub model: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cost_micros: u64,
}

/// Budget status returned after recording or checking spend against limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BudgetStatus {
    WithinBudget,
    SoftWarning,
    HardCapReached,
}

/// Tracks cumulative and rolling-window LLM expenditures in integer micro-USD.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpendLedger {
    soft_limit_micros: u64,
    hard_limit_micros: u64,
    total_micros: u64,
    next_seq: u64,
    entries: Vec<SpendEntry>,
    by_provider: BTreeMap<String, u64>,
    by_session: BTreeMap<String, u64>,
}

impl SpendLedger {
    /// Initializes a ledger with explicit soft-warning and hard-cap limits in micro-USD.
    pub fn new(soft_limit_micros: u64, hard_limit_micros: u64) -> Result<Self> {
        if hard_limit_micros == 0 {
            return Err(LlmRouterError::InvalidState(
                "hard_limit_micros must be greater than zero".to_owned(),
            ));
        }
        if soft_limit_micros > hard_limit_micros {
            return Err(LlmRouterError::InvalidState(
                "soft_limit_micros cannot exceed hard_limit_micros".to_owned(),
            ));
        }
        debug!(
            target: "llm_router",
            soft_limit_micros,
            hard_limit_micros,
            "initialized SpendLedger"
        );
        Ok(Self {
            soft_limit_micros,
            hard_limit_micros,
            total_micros: 0,
            next_seq: 1,
            entries: Vec::new(),
            by_provider: BTreeMap::new(),
            by_session: BTreeMap::new(),
        })
    }

    /// Checks whether an additional estimated charge fits within the hard cap.
    #[must_use]
    pub fn check_allowance(&self, estimated_micros: u64) -> BudgetStatus {
        let projected = self.total_micros.saturating_add(estimated_micros);
        if projected > self.hard_limit_micros {
            BudgetStatus::HardCapReached
        } else if projected >= self.soft_limit_micros {
            BudgetStatus::SoftWarning
        } else {
            BudgetStatus::WithinBudget
        }
    }

    /// Records a settled charge and returns the updated [`BudgetStatus`].
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        timestamp_ms: u64,
        session_id: impl Into<String>,
        provider: impl Into<String>,
        model: impl Into<String>,
        prompt_tokens: u64,
        completion_tokens: u64,
        cost_micros: u64,
    ) -> BudgetStatus {
        let sid = session_id.into();
        let prov = provider.into();
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.total_micros = self.total_micros.saturating_add(cost_micros);

        let prov_total = self.by_provider.entry(prov.clone()).or_insert(0);
        *prov_total = prov_total.saturating_add(cost_micros);

        let sess_total = self.by_session.entry(sid.clone()).or_insert(0);
        *sess_total = sess_total.saturating_add(cost_micros);

        self.entries.push(SpendEntry {
            sequence: seq,
            timestamp_ms,
            session_id: sid,
            provider: prov,
            model: model.into(),
            prompt_tokens,
            completion_tokens,
            cost_micros,
        });

        self.current_status()
    }

    /// Current cumulative budget status.
    #[must_use]
    pub fn current_status(&self) -> BudgetStatus {
        if self.total_micros >= self.hard_limit_micros {
            BudgetStatus::HardCapReached
        } else if self.total_micros >= self.soft_limit_micros {
            BudgetStatus::SoftWarning
        } else {
            BudgetStatus::WithinBudget
        }
    }

    /// Returns total micro-USD spent across the entire ledger.
    #[must_use]
    pub fn total_micros(&self) -> u64 {
        self.total_micros
    }

    /// Remaining micro-USD before reaching the hard cap.
    #[must_use]
    pub fn remaining_micros(&self) -> u64 {
        self.hard_limit_micros.saturating_sub(self.total_micros)
    }

    /// Total micro-USD recorded within `[now_ms - window_ms, now_ms]`.
    #[must_use]
    pub fn rolling_window_micros(&self, now_ms: u64, window_ms: u64) -> u64 {
        let cutoff = now_ms.saturating_sub(window_ms);
        self.entries
            .iter()
            .filter(|e| e.timestamp_ms >= cutoff && e.timestamp_ms <= now_ms)
            .map(|e| e.cost_micros)
            .fold(0u64, u64::saturating_add)
    }

    /// Total spend attributed to a specific provider.
    #[must_use]
    pub fn provider_total(&self, provider: &str) -> u64 {
        self.by_provider.get(provider).copied().unwrap_or(0)
    }

    /// Total spend attributed to a specific session.
    #[must_use]
    pub fn session_total(&self, session_id: &str) -> u64 {
        self.by_session.get(session_id).copied().unwrap_or(0)
    }

    /// Serializes the ledger snapshot to JSON.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Restores a ledger snapshot from JSON.
    pub fn from_json(payload: &str) -> Result<Self> {
        let ledger: Self = serde_json::from_str(payload)?;
        Ok(ledger)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_soft_warning_hard_cap_and_rolling_window() -> Result<()> {
        let mut ledger = SpendLedger::new(500, 1_000)?;
        assert_eq!(ledger.record(100, "s1", "anthropic", "sonnet", 100, 50, 300), BudgetStatus::WithinBudget);
        assert_eq!(ledger.record(250, "s1", "openai", "gpt-5", 100, 50, 250), BudgetStatus::SoftWarning);
        assert_eq!(ledger.check_allowance(500), BudgetStatus::HardCapReached);
        assert_eq!(ledger.rolling_window_micros(300, 100), 250);
        assert_eq!(ledger.provider_total("anthropic"), 300);
        assert_eq!(ledger.remaining_micros(), 450);

        let json = ledger.to_json()?;
        let restored = SpendLedger::from_json(&json)?;
        assert_eq!(restored.total_micros(), 550);
        Ok(())
    }
}
