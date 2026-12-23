//! Module `llm_router::router::health_probe`.
//!
//! Domain responsibility: readiness and liveness probe evaluation for local
//! `llama.cpp` servers and remote cloud providers, tracking consecutive failures,
//! latency degradation, and model warmness state.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};
use crate::router::router::ProviderKind;

/// Readiness state reported for a single inference backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProbeHealthStatus {
    #[default]
    Unknown,
    Healthy,
    Degraded,
    Unhealthy,
}

/// Configuration controlling probe thresholds and recovery hysteresis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthProbePolicy {
    pub degraded_latency_ms: u64,
    pub unhealthy_after_failures: u32,
    pub healthy_after_successes: u32,
}

impl Default for HealthProbePolicy {
    fn default() -> Self {
        Self {
            degraded_latency_ms: 2_500,
            unhealthy_after_failures: 3,
            healthy_after_successes: 2,
        }
    }
}

/// Tracked health counters for one provider endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderHealthRecord {
    pub provider: ProviderKind,
    pub status: ProbeHealthStatus,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
    pub last_rtt_ms: Option<u64>,
    pub last_error: Option<String>,
}

/// Tracks liveness transitions across all configured LLM inference providers.
#[derive(Debug, Clone)]
pub struct HealthProbeTracker {
    policy: HealthProbePolicy,
    providers: HashMap<ProviderKind, ProviderHealthRecord>,
}

impl Default for HealthProbeTracker {
    fn default() -> Self {
        Self {
            policy: HealthProbePolicy::default(),
            providers: HashMap::new(),
        }
    }
}

impl HealthProbeTracker {
    /// Creates a new tracker validating positive hysteresis thresholds.
    pub fn new(policy: HealthProbePolicy) -> Result<Self> {
        if policy.unhealthy_after_failures == 0 || policy.healthy_after_successes == 0 {
            return Err(LlmRouterError::InvalidState(
                "health probe thresholds must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            policy,
            providers: HashMap::new(),
        })
    }

    /// Records a successful probe response with round-trip latency `rtt_ms`.
    pub fn record_success(&mut self, provider: ProviderKind, rtt_ms: u64) -> ProbeHealthStatus {
        let rec = self.entry_mut(provider);
        rec.consecutive_failures = 0;
        rec.consecutive_successes = rec.consecutive_successes.saturating_add(1);
        rec.last_rtt_ms = Some(rtt_ms);
        rec.last_error = None;

        rec.status = if rtt_ms > self.policy.degraded_latency_ms {
            ProbeHealthStatus::Degraded
        } else if rec.consecutive_successes >= self.policy.healthy_after_successes
            || rec.status == ProbeHealthStatus::Unknown
        {
            ProbeHealthStatus::Healthy
        } else {
            ProbeHealthStatus::Degraded
        };

        debug!(
            target: "llm_router",
            provider = ?provider,
            rtt_ms,
            status = ?rec.status,
            "recorded successful provider health probe"
        );
        rec.status
    }

    /// Records a failed probe attempt and transitions to `Degraded` / `Unhealthy` as needed.
    pub fn record_failure(
        &mut self,
        provider: ProviderKind,
        reason: impl Into<String>,
    ) -> ProbeHealthStatus {
        let err_msg = reason.into();
        let rec = self.entry_mut(provider);
        rec.consecutive_successes = 0;
        rec.consecutive_failures = rec.consecutive_failures.saturating_add(1);
        rec.last_error = Some(err_msg);

        rec.status = if rec.consecutive_failures >= self.policy.unhealthy_after_failures {
            ProbeHealthStatus::Unhealthy
        } else {
            ProbeHealthStatus::Degraded
        };
        rec.status
    }

    /// Returns the current [`ProbeHealthStatus`] for `provider`.
    #[must_use]
    pub fn status(&self, provider: ProviderKind) -> ProbeHealthStatus {
        self.providers
            .get(&provider)
            .map_or(ProbeHealthStatus::Unknown, |r| r.status)
    }

    fn entry_mut(&mut self, provider: ProviderKind) -> &mut ProviderHealthRecord {
        self.providers
            .entry(provider)
            .or_insert_with(|| ProviderHealthRecord {
                provider,
                status: ProbeHealthStatus::Unknown,
                consecutive_failures: 0,
                consecutive_successes: 0,
                last_rtt_ms: None,
                last_error: None,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions_healthy_to_unhealthy_and_recovers_with_hysteresis() -> Result<()> {
        let mut tracker = HealthProbeTracker::new(HealthProbePolicy {
            degraded_latency_ms: 1000,
            unhealthy_after_failures: 2,
            healthy_after_successes: 2,
        })?;
        assert_eq!(
            tracker.record_failure(ProviderKind::LlamaCpp, "timeout"),
            ProbeHealthStatus::Degraded
        );
        assert_eq!(
            tracker.record_failure(ProviderKind::LlamaCpp, "conn refused"),
            ProbeHealthStatus::Unhealthy
        );
        assert_eq!(
            tracker.record_success(ProviderKind::LlamaCpp, 120),
            ProbeHealthStatus::Degraded
        );
        assert_eq!(
            tracker.record_success(ProviderKind::LlamaCpp, 110),
            ProbeHealthStatus::Healthy
        );
        Ok(())
    }
}
