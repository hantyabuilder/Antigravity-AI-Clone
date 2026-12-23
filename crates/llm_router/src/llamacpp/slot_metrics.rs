//! Module `llm_router::llamacpp::slot_metrics`.
//!
//! Domain responsibility: parsing `llama.cpp` `/slots` telemetry snapshots,
//! computing KV-cache prefix hit rates, prompt-eval vs generation throughput,
//! and slot saturation metrics for Mission Control diagnostics.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Telemetry snapshot for one `llama.cpp` server KV slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlamaSlotSnapshot {
    pub id: usize,
    pub is_processing: bool,
    pub n_ctx: u32,
    pub prompt_tokens_evaluated: u64,
    pub prompt_tokens_reused_from_cache: u64,
    pub predicted_tokens: u64,
    pub predicted_ms: u64,
}

impl LlamaSlotSnapshot {
    /// Returns fraction `[0.0, 1.0]` of prompt tokens served from cached KV entries.
    #[must_use]
    pub fn cache_reuse_ratio(&self) -> f64 {
        let total = self
            .prompt_tokens_evaluated
            .saturating_add(self.prompt_tokens_reused_from_cache);
        if total == 0 {
            0.0
        } else {
            (self.prompt_tokens_reused_from_cache as f64) / (total as f64)
        }
    }

    /// Computes generation speed in tokens/sec for this slot.
    #[must_use]
    pub fn decode_tokens_per_sec(&self) -> f64 {
        if self.predicted_tokens == 0 || self.predicted_ms == 0 {
            0.0
        } else {
            (self.predicted_tokens as f64) * 1000.0 / (self.predicted_ms as f64)
        }
    }
}

/// Aggregated health and utilization metrics across all slots of a local `llama.cpp` process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlamaPoolTelemetry {
    pub total_slots: usize,
    pub active_slots: usize,
    pub utilization_ratio: f64,
    pub overall_cache_reuse_ratio: f64,
    pub aggregate_decode_tps: f64,
}

/// Aggregates a slice of [`LlamaSlotSnapshot`]s into pool-wide telemetry.
pub fn summarize_slot_pool(slots: &[LlamaSlotSnapshot]) -> Result<LlamaPoolTelemetry> {
    if slots.is_empty() {
        return Err(LlmRouterError::InvalidState(
            "cannot summarize empty llama.cpp slot slice".to_owned(),
        ));
    }
    let total_slots = slots.len();
    let active_slots = slots.iter().filter(|s| s.is_processing).count();

    let mut total_eval = 0u64;
    let mut total_reused = 0u64;
    let mut total_pred = 0u64;
    let mut total_pred_ms = 0u64;

    for s in slots {
        total_eval = total_eval.saturating_add(s.prompt_tokens_evaluated);
        total_reused = total_reused.saturating_add(s.prompt_tokens_reused_from_cache);
        total_pred = total_pred.saturating_add(s.predicted_tokens);
        total_pred_ms = total_pred_ms.saturating_add(s.predicted_ms);
    }

    let prompt_denom = total_eval.saturating_add(total_reused);
    let overall_cache_reuse_ratio = if prompt_denom == 0 {
        0.0
    } else {
        (total_reused as f64) / (prompt_denom as f64)
    };
    let aggregate_decode_tps = if total_pred_ms == 0 {
        0.0
    } else {
        (total_pred as f64) * 1000.0 / (total_pred_ms as f64)
    };
    let utilization_ratio = (active_slots as f64) / (total_slots as f64);

    debug!(
        target: "llm_router",
        total_slots,
        active_slots,
        overall_cache_reuse_ratio,
        "computed llama.cpp slot pool telemetry"
    );

    Ok(LlamaPoolTelemetry {
        total_slots,
        active_slots,
        utilization_ratio,
        overall_cache_reuse_ratio,
        aggregate_decode_tps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_kv_cache_reuse_and_decode_tps() -> Result<()> {
        let slots = vec![
            LlamaSlotSnapshot {
                id: 0,
                is_processing: true,
                n_ctx: 32_768,
                prompt_tokens_evaluated: 200,
                prompt_tokens_reused_from_cache: 800,
                predicted_tokens: 120,
                predicted_ms: 2_000,
            },
            LlamaSlotSnapshot {
                id: 1,
                is_processing: false,
                n_ctx: 32_768,
                prompt_tokens_evaluated: 0,
                prompt_tokens_reused_from_cache: 0,
                predicted_tokens: 0,
                predicted_ms: 0,
            },
        ];

        let summary = summarize_slot_pool(&slots)?;
        assert_eq!(summary.active_slots, 1);
        assert!((summary.utilization_ratio - 0.5).abs() < 0.001);
        assert!((summary.overall_cache_reuse_ratio - 0.8).abs() < 0.001);
        assert!((summary.aggregate_decode_tps - 60.0).abs() < 0.01);
        Ok(())
    }
}
