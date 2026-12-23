//! Module `llm_router::router::retry_backoff`.
//!
//! Domain responsibility: exponential backoff scheduling with deterministic
//! jitter, `Retry-After` honoring, and error/HTTP retryability classification.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Classification determining whether a failed inference call may be retried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    TransientRateLimit,
    TransientUpstream,
    TimeoutOrTransport,
    PermanentClientError,
    BudgetOrPolicyStop,
}

impl FailureClass {
    /// Returns `true` when retrying the same target after backoff is sensible.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::TransientRateLimit | Self::TransientUpstream | Self::TimeoutOrTransport
        )
    }
}

/// Configuration for exponential retry delays and jitter bounds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
    pub jitter_ratio: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay_ms: 300,
            max_delay_ms: 15_000,
            backoff_multiplier: 2.0,
            jitter_ratio: 0.25,
        }
    }
}

impl RetryPolicy {
    /// Validates finite numeric bounds on retry delays and ratios.
    pub fn validate(&self) -> Result<()> {
        if self.base_delay_ms == 0 {
            return Err(LlmRouterError::InvalidState(
                "retry base_delay_ms must be greater than zero".to_owned(),
            ));
        }
        if self.max_delay_ms < self.base_delay_ms {
            return Err(LlmRouterError::InvalidState(
                "retry max_delay_ms must be >= base_delay_ms".to_owned(),
            ));
        }
        if !self.backoff_multiplier.is_finite() || self.backoff_multiplier < 1.0 {
            return Err(LlmRouterError::InvalidState(
                "backoff_multiplier must be finite and >= 1.0".to_owned(),
            ));
        }
        if !self.jitter_ratio.is_finite() || self.jitter_ratio < 0.0 || self.jitter_ratio > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "jitter_ratio must be finite within [0.0, 1.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Decision returned by [`BackoffScheduler::next_decision`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RetryDecision {
    RetryAfterMs {
        attempt: u32,
        delay_ms: u64,
        class: FailureClass,
    },
    Abort {
        class: FailureClass,
    },
}

/// Classifies an upstream HTTP status code into [`FailureClass`].
#[must_use]
pub fn classify_http_status(status: u16) -> FailureClass {
    match status {
        429 => FailureClass::TransientRateLimit,
        408 | 425 => FailureClass::TimeoutOrTransport,
        500..=599 => FailureClass::TransientUpstream,
        _ => FailureClass::PermanentClientError,
    }
}

/// Classifies an [`LlmRouterError`] for retry or immediate fallback decisions.
#[must_use]
pub fn classify_router_error(err: &LlmRouterError) -> FailureClass {
    match err {
        LlmRouterError::ProviderStatus { status, .. } => classify_http_status(*status),
        LlmRouterError::Timeout(_)
        | LlmRouterError::Http(_)
        | LlmRouterError::StreamClosed(_)
        | LlmRouterError::SlotPoolExhausted { .. } => FailureClass::TimeoutOrTransport,
        LlmRouterError::BudgetExceeded { .. }
        | LlmRouterError::InvalidGrammar(_)
        | LlmRouterError::InvalidState(_) => FailureClass::BudgetOrPolicyStop,
        LlmRouterError::Io(_) => FailureClass::TransientUpstream,
        LlmRouterError::Serialization(_)
        | LlmRouterError::NotFound(_)
        | LlmRouterError::Protocol(_) => FailureClass::PermanentClientError,
    }
}

/// Deterministic exponential backoff scheduler with full or partial jitter.
#[derive(Debug, Clone)]
pub struct BackoffScheduler {
    policy: RetryPolicy,
    seed: u64,
}

impl BackoffScheduler {
    /// Constructs a validated scheduler seeded for repeatable jitter.
    pub fn new(policy: RetryPolicy, seed: u64) -> Result<Self> {
        policy.validate()?;
        Ok(Self { policy, seed })
    }

    /// Computes delay for `attempt` (0-indexed), optionally respecting `retry_after_secs`.
    #[must_use]
    pub fn next_decision(
        &self,
        attempt: u32,
        class: FailureClass,
        retry_after_secs: Option<u64>,
    ) -> RetryDecision {
        if !class.is_retryable() || attempt >= self.policy.max_retries {
            return RetryDecision::Abort { class };
        }

        let exp = self
            .policy
            .backoff_multiplier
            .powi(i32::try_from(attempt).unwrap_or(16));
        let raw_ms = ((self.policy.base_delay_ms as f64) * exp).min(self.policy.max_delay_ms as f64);

        let unit = deterministic_unit(self.seed, attempt);
        let jitter_span = raw_ms * self.policy.jitter_ratio;
        let jittered = (raw_ms - (jitter_span * 0.5) + (jitter_span * unit))
            .clamp(self.policy.base_delay_ms as f64, self.policy.max_delay_ms as f64);

        let mut delay_ms = jittered.round() as u64;
        if let Some(secs) = retry_after_secs {
            let hinted_ms = secs.saturating_mul(1000).min(self.policy.max_delay_ms);
            delay_ms = delay_ms.max(hinted_ms);
        }

        debug!(
            target: "llm_router",
            attempt,
            delay_ms,
            ?class,
            "scheduled retry backoff"
        );
        RetryDecision::RetryAfterMs {
            attempt: attempt + 1,
            delay_ms,
            class,
        }
    }
}

fn deterministic_unit(seed: u64, attempt: u32) -> f64 {
    let mut x = seed ^ (u64::from(attempt).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    ((x >> 11) as f64) / ((1u64 << 53) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_exponential_backoff_and_respects_retry_after() -> Result<()> {
        let scheduler = BackoffScheduler::new(RetryPolicy::default(), 42)?;
        match scheduler.next_decision(0, FailureClass::TransientRateLimit, Some(4)) {
            RetryDecision::RetryAfterMs {
                attempt, delay_ms, ..
            } => {
                assert_eq!(attempt, 1);
                assert!(delay_ms >= 4000);
                assert!(delay_ms <= 15_000);
            }
            RetryDecision::Abort { .. } => {
                return Err(LlmRouterError::InvalidState("expected retry".to_owned()));
            }
        }

        assert_eq!(
            scheduler.next_decision(3, FailureClass::TransientUpstream, None),
            RetryDecision::Abort {
                class: FailureClass::TransientUpstream
            }
        );
        Ok(())
    }

    #[test]
    fn classifies_permanent_errors_as_non_retryable() {
        let budget_err = LlmRouterError::BudgetExceeded {
            requested: 100,
            remaining: 10,
        };
        assert!(!classify_router_error(&budget_err).is_retryable());
        assert_eq!(classify_http_status(401), FailureClass::PermanentClientError);
        assert_eq!(classify_http_status(503), FailureClass::TransientUpstream);
    }
}
