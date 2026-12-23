//! Module `llm_router::router::latency_tracker`.
//!
//! Domain responsibility: bounded sliding-window latency and throughput (tok/s)
//! tracking with p50/p95 quantile computation and EWMA smoothing per inference route.

use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};
use crate::router::router::ProviderKind;

/// Immutable observation recorded after a completion stream finishes or fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LatencySample {
    pub provider: ProviderKind,
    pub model: String,
    pub ttft_ms: u64,
    pub total_ms: u64,
    pub completion_tokens: u64,
    pub succeeded: bool,
}

/// Aggregated latency and throughput statistics for one `(provider, model)` route.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteLatencySnapshot {
    pub provider: ProviderKind,
    pub model: String,
    pub sample_count: usize,
    pub error_count: u64,
    pub p50_ttft_ms: u64,
    pub p95_ttft_ms: u64,
    pub ewma_ttft_ms: f64,
    pub avg_tokens_per_sec: f64,
}

#[derive(Debug, Clone)]
struct RouteWindow {
    samples: VecDeque<LatencySample>,
    ewma_ttft_ms: f64,
    error_count: u64,
}

impl RouteWindow {
    fn new() -> Self {
        Self {
            samples: VecDeque::new(),
            ewma_ttft_ms: 0.0,
            error_count: 0,
        }
    }
}

/// Tracks per-route TTFT, total request latency, and decoded tokens per second.
#[derive(Debug, Clone)]
pub struct LatencyTracker {
    window_capacity: usize,
    ewma_alpha: f64,
    routes: HashMap<(ProviderKind, String), RouteWindow>,
}

impl Default for LatencyTracker {
    fn default() -> Self {
        Self {
            window_capacity: 64,
            ewma_alpha: 0.25,
            routes: HashMap::new(),
        }
    }
}

impl LatencyTracker {
    /// Creates a new tracker with explicit sliding window capacity and EWMA alpha in `(0.0, 1.0]`.
    pub fn new(window_capacity: usize, ewma_alpha: f64) -> Result<Self> {
        if window_capacity == 0 {
            return Err(LlmRouterError::InvalidState(
                "window_capacity must be greater than zero".to_owned(),
            ));
        }
        if !ewma_alpha.is_finite() || ewma_alpha <= 0.0 || ewma_alpha > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "ewma_alpha must be finite and within (0.0, 1.0]".to_owned(),
            ));
        }
        Ok(Self {
            window_capacity,
            ewma_alpha,
            routes: HashMap::new(),
        })
    }

    /// Appends a latency observation to the sliding window for `(sample.provider, sample.model)`.
    pub fn record(&mut self, sample: LatencySample) -> Result<()> {
        if sample.model.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "latency sample model cannot be empty".to_owned(),
            ));
        }
        let key = (sample.provider, sample.model.clone());
        let entry = self.routes.entry(key).or_insert_with(RouteWindow::new);

        if !sample.succeeded {
            entry.error_count = entry.error_count.saturating_add(1);
        }

        let ttft_f = sample.ttft_ms as f64;
        if entry.samples.is_empty() {
            entry.ewma_ttft_ms = ttft_f;
        } else {
            entry.ewma_ttft_ms =
                self.ewma_alpha * ttft_f + (1.0 - self.ewma_alpha) * entry.ewma_ttft_ms;
        }

        if entry.samples.len() >= self.window_capacity {
            entry.samples.pop_front();
        }
        debug!(
            target: "llm_router",
            provider = ?sample.provider,
            model = %sample.model,
            ttft_ms = sample.ttft_ms,
            "recorded route latency sample"
        );
        entry.samples.push_back(sample);
        Ok(())
    }

    /// Computes a quantile and throughput snapshot for `(provider, model)` when samples exist.
    #[must_use]
    pub fn snapshot(&self, provider: ProviderKind, model: &str) -> Option<RouteLatencySnapshot> {
        let win = self.routes.get(&(provider, model.to_owned()))?;
        if win.samples.is_empty() {
            return None;
        }
        let mut ttfts: Vec<u64> = win.samples.iter().map(|s| s.ttft_ms).collect();
        ttfts.sort_unstable();

        let p50_ttft_ms = percentile(&ttfts, 50);
        let p95_ttft_ms = percentile(&ttfts, 95);

        let mut total_tokens = 0u64;
        let mut total_gen_ms = 0u64;
        for sample in &win.samples {
            if sample.succeeded && sample.completion_tokens > 0 {
                let gen_ms = sample.total_ms.saturating_sub(sample.ttft_ms).max(1);
                total_tokens = total_tokens.saturating_add(sample.completion_tokens);
                total_gen_ms = total_gen_ms.saturating_add(gen_ms);
            }
        }

        let avg_tokens_per_sec = if total_gen_ms == 0 {
            0.0
        } else {
            (total_tokens as f64) * 1000.0 / (total_gen_ms as f64)
        };

        Some(RouteLatencySnapshot {
            provider,
            model: model.to_owned(),
            sample_count: win.samples.len(),
            error_count: win.error_count,
            p50_ttft_ms,
            p95_ttft_ms,
            ewma_ttft_ms: win.ewma_ttft_ms,
            avg_tokens_per_sec,
        })
    }

    /// Compares two routes by EWMA TTFT and returns whichever is currently faster.
    #[must_use]
    pub fn faster_route<'a>(
        &self,
        a: (ProviderKind, &'a str),
        b: (ProviderKind, &'a str),
    ) -> (ProviderKind, &'a str) {
        let snap_a = self.snapshot(a.0, a.1);
        let snap_b = self.snapshot(b.0, b.1);
        match (snap_a, snap_b) {
            (Some(sa), Some(sb)) => {
                if sa.ewma_ttft_ms <= sb.ewma_ttft_ms {
                    a
                } else {
                    b
                }
            }
            (Some(_), None) => a,
            (None, Some(_)) => b,
            (None, None) => a,
        }
    }
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let clamped = pct.min(100);
    let idx = sorted.len().saturating_sub(1) * clamped / 100;
    sorted[idx]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_percentiles_and_tokens_per_sec() -> Result<()> {
        let mut tracker = LatencyTracker::new(8, 0.5)?;
        for (ttft, total, toks) in [(100, 1100, 50), (200, 1200, 50), (300, 1300, 50)] {
            tracker.record(LatencySample {
                provider: ProviderKind::LlamaCpp,
                model: "qwen2.5-coder-32b".to_owned(),
                ttft_ms: ttft,
                total_ms: total,
                completion_tokens: toks,
                succeeded: true,
            })?;
        }

        let snap = tracker
            .snapshot(ProviderKind::LlamaCpp, "qwen2.5-coder-32b")
            .ok_or_else(|| LlmRouterError::NotFound("missing snapshot".to_owned()))?;
        assert_eq!(snap.p50_ttft_ms, 200);
        assert_eq!(snap.p95_ttft_ms, 200);
        assert!((snap.avg_tokens_per_sec - 50.0).abs() < 0.01);
        Ok(())
    }
}
