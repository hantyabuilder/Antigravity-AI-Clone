//! Module `llm_router::budget::cost_table`.
//!
//! Domain responsibility: exact integer micro-USD token pricing table for local
//! and cloud LLM models with prefix fallback and custom rate overrides.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Pricing rates denominated in micro-USD (`1e-6` USD) per 1,000,000 tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ModelPricing {
    pub input_micros_per_m: u64,
    pub cached_input_micros_per_m: u64,
    pub output_micros_per_m: u64,
}

impl ModelPricing {
    /// Zero-cost pricing tier for local `llama.cpp` inference.
    #[must_use]
    pub const fn local_free() -> Self {
        Self {
            input_micros_per_m: 0,
            cached_input_micros_per_m: 0,
            output_micros_per_m: 0,
        }
    }

    /// Computes exact rounded-up cost in micro-USD using saturating integer math.
    #[must_use]
    pub fn estimate_cost_micros(
        self,
        prompt_tokens: u64,
        cached_prompt_tokens: u64,
        completion_tokens: u64,
    ) -> u64 {
        let cached = cached_prompt_tokens.min(prompt_tokens);
        let uncached = prompt_tokens.saturating_sub(cached);

        let input_cost = mul_div_ceil(uncached, self.input_micros_per_m, 1_000_000);
        let cached_cost = mul_div_ceil(cached, self.cached_input_micros_per_m, 1_000_000);
        let output_cost = mul_div_ceil(completion_tokens, self.output_micros_per_m, 1_000_000);
        input_cost
            .saturating_add(cached_cost)
            .saturating_add(output_cost)
    }
}

/// Lookup table mapping provider/model identifiers to exact [`ModelPricing`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CostTable {
    rates: BTreeMap<String, ModelPricing>,
}

impl CostTable {
    /// Creates an empty pricing table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rates: BTreeMap::new(),
        }
    }

    /// Creates a table seeded with default local and frontier cloud rate profiles.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut table = Self::new();
        table.set_rate("local/llamacpp", ModelPricing::local_free());
        table.set_rate(
            "anthropic/claude-sonnet",
            ModelPricing {
                input_micros_per_m: 3_000_000,
                cached_input_micros_per_m: 300_000,
                output_micros_per_m: 15_000_000,
            },
        );
        table.set_rate(
            "openai/gpt-5",
            ModelPricing {
                input_micros_per_m: 2_500_000,
                cached_input_micros_per_m: 625_000,
                output_micros_per_m: 10_000_000,
            },
        );
        table.set_rate(
            "gemini/gemini-2.5-pro",
            ModelPricing {
                input_micros_per_m: 1_250_000,
                cached_input_micros_per_m: 312_500,
                output_micros_per_m: 10_000_000,
            },
        );
        table.set_rate(
            "gemini/gemini-2.5-flash",
            ModelPricing {
                input_micros_per_m: 300_000,
                cached_input_micros_per_m: 75_000,
                output_micros_per_m: 2_500_000,
            },
        );
        table
    }

    /// Inserts or overrides a normalized lowercase pricing key.
    pub fn set_rate(&mut self, model_key: &str, pricing: ModelPricing) {
        self.rates.insert(model_key.trim().to_ascii_lowercase(), pricing);
    }

    /// Resolves pricing by exact match, then longest matching prefix.
    #[must_use]
    pub fn lookup(&self, model_key: &str) -> Option<ModelPricing> {
        let norm = model_key.trim().to_ascii_lowercase();
        if let Some(&exact) = self.rates.get(&norm) {
            return Some(exact);
        }
        let mut best: Option<(&str, ModelPricing)> = None;
        for (prefix, &pricing) in &self.rates {
            if norm.starts_with(prefix.as_str()) {
                let replace = best.is_none_or(|(b, _)| prefix.len() > b.len());
                if replace {
                    best = Some((prefix.as_str(), pricing));
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// Estimates cost in micro-USD, returning an error if the model has no known rate.
    pub fn estimate(
        &self,
        model_key: &str,
        prompt_tokens: u64,
        cached_prompt_tokens: u64,
        completion_tokens: u64,
    ) -> Result<u64> {
        let pricing = self
            .lookup(model_key)
            .ok_or_else(|| LlmRouterError::NotFound(format!("pricing for model '{model_key}'")))?;
        Ok(pricing.estimate_cost_micros(prompt_tokens, cached_prompt_tokens, completion_tokens))
    }
}

fn mul_div_ceil(a: u64, b: u64, denom: u64) -> u64 {
    if denom == 0 || a == 0 || b == 0 {
        return 0;
    }
    let prod = u128::from(a).saturating_mul(u128::from(b));
    let d = u128::from(denom);
    let q = (prod.saturating_add(d.saturating_sub(1))) / d;
    u64::try_from(q).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_exact_prefix_and_computes_exact_micros() -> Result<()> {
        let table = CostTable::with_defaults();
        assert_eq!(table.estimate("local/llamacpp", 50_000, 0, 2_000)?, 0);
        // 1M uncached input ($3) + 1M output ($15) = 18_000_000 micro-USD.
        let cost = table.estimate("anthropic/claude-sonnet-4", 1_000_000, 0, 1_000_000)?;
        assert_eq!(cost, 18_000_000);
        // Cached discount: 1M cached ($0.30) + 0 output = 300_000 micro-USD.
        let cached = table.estimate("anthropic/claude-sonnet-4", 1_000_000, 1_000_000, 0)?;
        assert_eq!(cached, 300_000);
        assert!(table.estimate("unknown/model", 10, 0, 10).is_err());
        Ok(())
    }
}
