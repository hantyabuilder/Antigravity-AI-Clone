//! Session token budget enforcement and reservation ledger.

use serde::{Deserialize, Serialize};

use crate::error::{LlmRouterError, Result};

/// Token consumption reported by a completed inference call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cached_tokens: u64,
}

impl TokenUsage {
    /// Total tokens billed or consumed (prompt + completion).
    #[must_use]
    pub fn total(&self) -> u64 {
        self.prompt_tokens.saturating_add(self.completion_tokens)
    }
}

/// Immutable snapshot of current budget utilization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetSnapshot {
    pub limit_tokens: u64,
    pub consumed_tokens: u64,
    pub reserved_tokens: u64,
    pub cached_tokens: u64,
    pub remaining_tokens: u64,
}

/// Tracks hard token limits using reserve/settle/release accounting for parallel agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenBudget {
    limit_tokens: u64,
    consumed_tokens: u64,
    reserved_tokens: u64,
    cached_tokens: u64,
}

impl TokenBudget {
    /// Creates a new session budget capped at `limit_tokens`.
    #[must_use]
    pub fn new(limit_tokens: u64) -> Self {
        Self {
            limit_tokens,
            consumed_tokens: 0,
            reserved_tokens: 0,
            cached_tokens: 0,
        }
    }

    /// Reserves tokens ahead of dispatch, rejecting requests that exceed remaining headroom.
    pub fn reserve(&mut self, requested: u64) -> Result<()> {
        let remaining = self.remaining();
        if requested > remaining {
            return Err(LlmRouterError::BudgetExceeded {
                requested,
                remaining,
            });
        }
        self.reserved_tokens = self.reserved_tokens.saturating_add(requested);
        Ok(())
    }

    /// Releases a prior reservation after a failed or cancelled call.
    pub fn release(&mut self, reserved: u64) {
        self.reserved_tokens = self.reserved_tokens.saturating_sub(reserved);
    }

    /// Replaces a reservation with actual observed usage from the provider response.
    pub fn settle(&mut self, reserved: u64, usage: TokenUsage) {
        self.reserved_tokens = self.reserved_tokens.saturating_sub(reserved);
        self.consumed_tokens = self.consumed_tokens.saturating_add(usage.total());
        self.cached_tokens = self.cached_tokens.saturating_add(usage.cached_tokens);
    }

    /// Remaining tokens available for new reservations.
    #[must_use]
    pub fn remaining(&self) -> u64 {
        let committed = self.consumed_tokens.saturating_add(self.reserved_tokens);
        self.limit_tokens.saturating_sub(committed)
    }

    /// Returns a serializable accounting snapshot.
    #[must_use]
    pub fn snapshot(&self) -> BudgetSnapshot {
        BudgetSnapshot {
            limit_tokens: self.limit_tokens,
            consumed_tokens: self.consumed_tokens,
            reserved_tokens: self.reserved_tokens,
            cached_tokens: self.cached_tokens,
            remaining_tokens: self.remaining(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_settle_and_reject_over_budget() -> Result<()> {
        let mut budget = TokenBudget::new(1000);
        budget.reserve(600)?;
        assert_eq!(budget.remaining(), 400);

        budget.settle(
            600,
            TokenUsage {
                prompt_tokens: 300,
                completion_tokens: 150,
                cached_tokens: 120,
            },
        );
        assert_eq!(budget.remaining(), 550);
        assert_eq!(budget.snapshot().cached_tokens, 120);

        assert!(matches!(
            budget.reserve(700),
            Err(LlmRouterError::BudgetExceeded {
                requested: 700,
                remaining: 550
            })
        ));
        Ok(())
    }
}
