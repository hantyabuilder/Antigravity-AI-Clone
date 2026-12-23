//! Module `llm_router::router::circuit_breaker`.
//!
//! Domain responsibility: deterministic per-provider circuit breaker state
//! machine preventing cascading fallback stalls during provider outages.

use crate::error::{LlmRouterError, Result};
use crate::router::router::ProviderKind;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// Lifecycle state of an inference provider circuit breaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

/// Tuning thresholds governing circuit opening and recovery probing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitConfig {
    pub failure_threshold: u32,
    pub success_threshold: u32,
    pub cooldown_ms: u64,
    pub half_open_max_probes: u32,
}

impl Default for CircuitConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 4,
            success_threshold: 2,
            cooldown_ms: 30_000,
            half_open_max_probes: 1,
        }
    }
}

impl CircuitConfig {
    /// Validates non-zero circuit breaker thresholds.
    pub fn validate(&self) -> Result<()> {
        if self.failure_threshold == 0 || self.success_threshold == 0 {
            return Err(LlmRouterError::InvalidState(
                "failure_threshold and success_threshold must be > 0".to_owned(),
            ));
        }
        if self.half_open_max_probes == 0 {
            return Err(LlmRouterError::InvalidState(
                "half_open_max_probes must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Diagnostic snapshot exposed for telemetry and routing policy inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitMetrics {
    pub state: CircuitState,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
    pub active_probes: u32,
    pub total_requests: u64,
    pub rejected_requests: u64,
    pub open_transitions: u64,
}

/// Single-provider circuit breaker with deterministic timestamp inputs.
#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    provider: ProviderKind,
    config: CircuitConfig,
    state: CircuitState,
    consecutive_failures: u32,
    consecutive_successes: u32,
    active_probes: u32,
    opened_at_ms: u64,
    total_requests: u64,
    rejected_requests: u64,
    open_transitions: u64,
}

impl CircuitBreaker {
    /// Creates a new closed circuit breaker for `provider`.
    pub fn new(provider: ProviderKind, config: CircuitConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            provider,
            config,
            state: CircuitState::Closed,
            consecutive_failures: 0,
            consecutive_successes: 0,
            active_probes: 0,
            opened_at_ms: 0,
            total_requests: 0,
            rejected_requests: 0,
            open_transitions: 0,
        })
    }

    /// Evaluates whether a request may proceed at `now_ms`.
    pub fn try_acquire(&mut self, now_ms: u64) -> Result<bool> {
        self.total_requests = self.total_requests.saturating_add(1);
        match self.state {
            CircuitState::Closed => Ok(true),
            CircuitState::Open => {
                let elapsed = now_ms.saturating_sub(self.opened_at_ms);
                if elapsed >= self.config.cooldown_ms {
                    self.state = CircuitState::HalfOpen;
                    self.consecutive_successes = 0;
                    self.active_probes = 1;
                    debug!(
                        target: "llm_router",
                        provider = ?self.provider,
                        elapsed_ms = elapsed,
                        "circuit transitioned Open -> HalfOpen"
                    );
                    Ok(true)
                } else {
                    self.rejected_requests = self.rejected_requests.saturating_add(1);
                    Ok(false)
                }
            }
            CircuitState::HalfOpen => {
                if self.active_probes < self.config.half_open_max_probes {
                    self.active_probes = self.active_probes.saturating_add(1);
                    Ok(true)
                } else {
                    self.rejected_requests = self.rejected_requests.saturating_add(1);
                    Ok(false)
                }
            }
        }
    }

    /// Records a successful inference attempt and closes a recovering circuit.
    pub fn record_success(&mut self) {
        self.consecutive_failures = 0;
        match self.state {
            CircuitState::Closed => {}
            CircuitState::HalfOpen => {
                self.active_probes = self.active_probes.saturating_sub(1);
                self.consecutive_successes = self.consecutive_successes.saturating_add(1);
                if self.consecutive_successes >= self.config.success_threshold {
                    self.state = CircuitState::Closed;
                    self.consecutive_successes = 0;
                    debug!(
                        target: "llm_router",
                        provider = ?self.provider,
                        "circuit recovered HalfOpen -> Closed"
                    );
                }
            }
            CircuitState::Open => {
                self.state = CircuitState::Closed;
                self.consecutive_successes = 0;
            }
        }
    }

    /// Records a failed inference attempt at `now_ms`, tripping open if needed.
    pub fn record_failure(&mut self, now_ms: u64) {
        self.consecutive_successes = 0;
        match self.state {
            CircuitState::Closed => {
                self.consecutive_failures = self.consecutive_failures.saturating_add(1);
                if self.consecutive_failures >= self.config.failure_threshold {
                    self.trip_open(now_ms);
                }
            }
            CircuitState::HalfOpen => {
                self.active_probes = self.active_probes.saturating_sub(1);
                self.trip_open(now_ms);
            }
            CircuitState::Open => {
                self.opened_at_ms = now_ms;
            }
        }
    }

    /// Immediately resets the circuit back to [`CircuitState::Closed`].
    pub fn reset(&mut self) {
        self.state = CircuitState::Closed;
        self.consecutive_failures = 0;
        self.consecutive_successes = 0;
        self.active_probes = 0;
    }

    /// Returns an immutable metrics snapshot.
    #[must_use]
    pub fn metrics(&self) -> CircuitMetrics {
        CircuitMetrics {
            state: self.state,
            consecutive_failures: self.consecutive_failures,
            consecutive_successes: self.consecutive_successes,
            active_probes: self.active_probes,
            total_requests: self.total_requests,
            rejected_requests: self.rejected_requests,
            open_transitions: self.open_transitions,
        }
    }

    fn trip_open(&mut self, now_ms: u64) {
        self.state = CircuitState::Open;
        self.opened_at_ms = now_ms;
        self.active_probes = 0;
        self.open_transitions = self.open_transitions.saturating_add(1);
        warn!(
            target: "llm_router",
            provider = ?self.provider,
            failures = self.consecutive_failures,
            cooldown_ms = self.config.cooldown_ms,
            "provider circuit tripped Open"
        );
    }
}

/// Manages per-provider circuit breakers across all inference backends.
#[derive(Debug, Clone)]
pub struct CircuitBreakerRegistry {
    config: CircuitConfig,
    breakers: HashMap<ProviderKind, CircuitBreaker>,
}

impl CircuitBreakerRegistry {
    /// Initializes circuit breakers for all providers with shared `config`.
    pub fn new(config: CircuitConfig) -> Result<Self> {
        config.validate()?;
        let mut breakers = HashMap::new();
        for kind in [
            ProviderKind::LlamaCpp,
            ProviderKind::Anthropic,
            ProviderKind::OpenAi,
            ProviderKind::Gemini,
        ] {
            breakers.insert(kind, CircuitBreaker::new(kind, config)?);
        }
        Ok(Self { config, breakers })
    }

    /// Attempts to acquire dispatch permission for `provider` at `now_ms`.
    pub fn try_acquire(&mut self, provider: ProviderKind, now_ms: u64) -> Result<bool> {
        if let Some(breaker) = self.breakers.get_mut(&provider) {
            breaker.try_acquire(now_ms)
        } else {
            let mut created = CircuitBreaker::new(provider, self.config)?;
            let allowed = created.try_acquire(now_ms)?;
            self.breakers.insert(provider, created);
            Ok(allowed)
        }
    }

    /// Records completion outcome for `provider`.
    pub fn record_outcome(&mut self, provider: ProviderKind, success: bool, now_ms: u64) {
        if let Some(breaker) = self.breakers.get_mut(&provider) {
            if success {
                breaker.record_success();
            } else {
                breaker.record_failure(now_ms);
            }
        }
    }

    /// Returns current snapshot for `provider`.
    #[must_use]
    pub fn metrics(&self, provider: ProviderKind) -> Option<CircuitMetrics> {
        self.breakers.get(&provider).map(CircuitBreaker::metrics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_after_threshold_and_recovers_via_half_open_probes() -> Result<()> {
        let cfg = CircuitConfig {
            failure_threshold: 2,
            success_threshold: 2,
            cooldown_ms: 5_000,
            half_open_max_probes: 1,
        };
        let mut registry = CircuitBreakerRegistry::new(cfg)?;

        assert!(registry.try_acquire(ProviderKind::OpenAi, 1_000)?);
        registry.record_outcome(ProviderKind::OpenAi, false, 1_050);
        assert!(registry.try_acquire(ProviderKind::OpenAi, 1_100)?);
        registry.record_outcome(ProviderKind::OpenAi, false, 1_150);

        // Now Open; should reject before cooldown elapses.
        assert!(!registry.try_acquire(ProviderKind::OpenAi, 4_000)?);

        // Past cooldown -> transitions to HalfOpen, admitting 1 probe.
        assert!(registry.try_acquire(ProviderKind::OpenAi, 6_500)?);
        assert!(!registry.try_acquire(ProviderKind::OpenAi, 6_501)?);
        registry.record_outcome(ProviderKind::OpenAi, true, 6_600);

        assert!(registry.try_acquire(ProviderKind::OpenAi, 6_700)?);
        registry.record_outcome(ProviderKind::OpenAi, true, 6_800);

        let metrics = registry.metrics(ProviderKind::OpenAi);
        assert_eq!(metrics.map(|m| m.state), Some(CircuitState::Closed));
        assert_eq!(metrics.map(|m| m.open_transitions), Some(1));
        Ok(())
    }

    #[test]
    fn rejects_zero_thresholds() {
        let bad = CircuitConfig {
            failure_threshold: 0,
            ..CircuitConfig::default()
        };
        assert!(CircuitBreaker::new(ProviderKind::Gemini, bad).is_err());
    }
}
