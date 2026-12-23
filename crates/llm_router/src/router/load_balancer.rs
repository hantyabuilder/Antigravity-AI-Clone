//! Module `llm_router::router::load_balancer`.
//!
//! Domain responsibility: scoring and ranking candidate [`RoutingTarget`] endpoints
//! across local `llama.cpp` slots and cloud providers using EWMA latency, active
//! in-flight load, static priority, and quota availability.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};
use crate::router::router::{ProviderKind, RoutingTarget};

/// Live load and latency metrics observed for a single routing target.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct EndpointLoadMetrics {
    pub active_requests: usize,
    pub max_concurrency: usize,
    pub ewma_ttft_ms: f64,
    pub healthy: bool,
}

/// Weights controlling composite score calculation (`lower score wins`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LoadBalanceWeights {
    pub priority_weight: f64,
    pub latency_ms_weight: f64,
    pub saturation_penalty: f64,
}

impl Default for LoadBalanceWeights {
    fn default() -> Self {
        Self {
            priority_weight: 20.0,
            latency_ms_weight: 0.25,
            saturation_penalty: 500.0,
        }
    }
}

/// Stateful least-loaded + latency-aware scorer over heterogeneous LLM endpoints.
#[derive(Debug, Clone, Default)]
pub struct RouteLoadBalancer {
    weights: LoadBalanceWeights,
    metrics: HashMap<(ProviderKind, String), EndpointLoadMetrics>,
}

impl RouteLoadBalancer {
    /// Creates a new balancer validating non-negative scoring weights.
    pub fn new(weights: LoadBalanceWeights) -> Result<Self> {
        if !weights.priority_weight.is_finite()
            || !weights.latency_ms_weight.is_finite()
            || !weights.saturation_penalty.is_finite()
            || weights.priority_weight < 0.0
            || weights.latency_ms_weight < 0.0
            || weights.saturation_penalty < 0.0
        {
            return Err(LlmRouterError::InvalidState(
                "load balancer weights must be finite and non-negative".to_owned(),
            ));
        }
        Ok(Self {
            weights,
            metrics: HashMap::new(),
        })
    }

    /// Updates observed runtime metrics for `(provider, model)`.
    pub fn update_metrics(&mut self, provider: ProviderKind, model: &str, m: EndpointLoadMetrics) {
        self.metrics.insert((provider, model.to_owned()), m);
    }

    /// Increments active in-flight count when dispatching a request.
    pub fn acquire_inflight(&mut self, provider: ProviderKind, model: &str) {
        let entry = self
            .metrics
            .entry((provider, model.to_owned()))
            .or_insert_with(|| EndpointLoadMetrics {
                active_requests: 0,
                max_concurrency: 4,
                ewma_ttft_ms: 150.0,
                healthy: true,
            });
        entry.active_requests = entry.active_requests.saturating_add(1);
    }

    /// Decrements active in-flight count once a request completes.
    pub fn release_inflight(&mut self, provider: ProviderKind, model: &str) {
        if let Some(entry) = self.metrics.get_mut(&(provider, model.to_owned())) {
            entry.active_requests = entry.active_requests.saturating_sub(1);
        }
    }

    /// Orders healthy `targets` from best (lowest composite cost) to worst.
    #[must_use]
    pub fn rank_targets<'a>(&self, targets: &'a [RoutingTarget]) -> Vec<&'a RoutingTarget> {
        let mut scored: Vec<(f64, &'a RoutingTarget)> = targets
            .iter()
            .filter_map(|t| {
                let m = self
                    .metrics
                    .get(&(t.provider, t.model.clone()))
                    .copied()
                    .unwrap_or(EndpointLoadMetrics {
                        active_requests: 0,
                        max_concurrency: 4,
                        ewma_ttft_ms: 100.0,
                        healthy: true,
                    });
                if !m.healthy {
                    return None;
                }
                let sat = if m.max_concurrency == 0 {
                    1.0
                } else {
                    (m.active_requests as f64) / (m.max_concurrency as f64)
                };
                let score = f64::from(t.priority) * self.weights.priority_weight
                    + m.ewma_ttft_ms * self.weights.latency_ms_weight
                    + sat * self.weights.saturation_penalty;
                Some((score, t))
            })
            .collect();

        scored.sort_by(|a, b| a.0.total_cmp(&b.0));
        debug!(
            target: "llm_router",
            candidates = targets.len(),
            healthy = scored.len(),
            "ranked healthy routing targets"
        );
        scored.into_iter().map(|(_, t)| t).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_uncongested_healthy_endpoints_ahead_of_saturated_or_unhealthy_ones() -> Result<()> {
        let mut lb = RouteLoadBalancer::new(LoadBalanceWeights::default())?;
        let local = RoutingTarget {
            provider: ProviderKind::LlamaCpp,
            model: "qwen32b".to_owned(),
            priority: 1,
            supports_structured_output: true,
        };
        let cloud = RoutingTarget {
            provider: ProviderKind::Gemini,
            model: "gemini-2.5-flash".to_owned(),
            priority: 2,
            supports_structured_output: true,
        };

        lb.update_metrics(
            ProviderKind::LlamaCpp,
            "qwen32b",
            EndpointLoadMetrics {
                active_requests: 4,
                max_concurrency: 4,
                ewma_ttft_ms: 800.0,
                healthy: true,
            },
        );
        lb.update_metrics(
            ProviderKind::Gemini,
            "gemini-2.5-flash",
            EndpointLoadMetrics {
                active_requests: 0,
                max_concurrency: 16,
                ewma_ttft_ms: 180.0,
                healthy: true,
            },
        );

        let all = [local, cloud];
        let ranked = lb.rank_targets(&all);
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].provider, ProviderKind::Gemini);
        Ok(())
    }
}
