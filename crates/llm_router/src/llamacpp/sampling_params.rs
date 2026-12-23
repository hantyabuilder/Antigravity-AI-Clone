//! Module `llm_router::llamacpp::sampling_params`.
//!
//! Domain responsibility: full-spectrum `llama.cpp` sampling parameter
//! configuration, task-specific presets, DRY/XTC/Mirostat validation,
//! logit-bias safety bounds, and deterministic JSON payload projection.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tracing::debug;

use crate::error::{LlmRouterError, Result};
use crate::llamacpp::completion_req::LlamaCppSampling;

/// Task-tuned preset profiles for local `llama-server` inference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SamplingPreset {
    DeterministicCode,
    FimCompletion,
    BalancedChat,
    CreativeExploration,
    JsonGrammar,
}

/// Mirostat perplexity-feedback sampling mode supported by `llama.cpp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MirostatMode {
    #[default]
    Disabled = 0,
    MirostatV1 = 1,
    MirostatV2 = 2,
}

impl MirostatMode {
    /// Numeric wire flag expected by `llama-server` (`0`, `1`, or `2`).
    #[must_use]
    pub const fn as_wire_int(self) -> u8 {
        match self {
            Self::Disabled => 0,
            Self::MirostatV1 => 1,
            Self::MirostatV2 => 2,
        }
    }
}

/// Ordered sampler pipeline stage executed inside `llama.cpp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SamplerStage {
    Dry,
    TopK,
    TfsZ,
    TypicalP,
    TopP,
    MinP,
    Xtc,
    Temperature,
}

/// DRY (Don't Repeat Yourself) n-gram repetition penalty configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DryPenaltyConfig {
    /// Multiplicative penalty strength (`0.0` disables DRY).
    pub multiplier: f32,
    /// Exponential base applied per repeated token beyond `allowed_length`.
    pub base: f32,
    /// Minimum matched n-gram length before penalty engages.
    pub allowed_length: u32,
    /// Trailing context tokens inspected (`-1` scans entire context).
    pub penalty_last_n: i32,
    /// Boundary strings that reset DRY sequence matching.
    pub sequence_breakers: Vec<String>,
}

impl Default for DryPenaltyConfig {
    fn default() -> Self {
        Self {
            multiplier: 0.0,
            base: 1.75,
            allowed_length: 2,
            penalty_last_n: 0,
            sequence_breakers: vec!["\n".to_owned(), ":".to_owned(), "\"".to_owned()],
        }
    }
}

impl DryPenaltyConfig {
    /// Validates finite numerical bounds for DRY sampling.
    pub fn validate(&self) -> Result<()> {
        if !self.multiplier.is_finite() || self.multiplier < 0.0 || self.multiplier > 10.0 {
            return Err(LlmRouterError::InvalidState(
                "DRY multiplier must be finite and within [0.0, 10.0]".to_owned(),
            ));
        }
        if !self.base.is_finite() || self.base < 1.0 || self.base > 4.0 {
            return Err(LlmRouterError::InvalidState(
                "DRY base must be finite and within [1.0, 4.0]".to_owned(),
            ));
        }
        if self.penalty_last_n < -1 {
            return Err(LlmRouterError::InvalidState(
                "DRY penalty_last_n must be >= -1".to_owned(),
            ));
        }
        Ok(())
    }
}

/// XTC (Exclude Top Choices) diversity sampler configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct XtcConfig {
    /// Probability `[0.0, 1.0]` of removing top choices above `threshold`.
    pub probability: f32,
    /// Minimum token probability `(0.0, 0.5]` considered for XTC exclusion.
    pub threshold: f32,
}

impl Default for XtcConfig {
    fn default() -> Self {
        Self {
            probability: 0.0,
            threshold: 0.1,
        }
    }
}

impl XtcConfig {
    /// Validates finite probability and threshold bounds.
    pub fn validate(&self) -> Result<()> {
        if !self.probability.is_finite() || self.probability < 0.0 || self.probability > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "XTC probability must be within [0.0, 1.0]".to_owned(),
            ));
        }
        if !self.threshold.is_finite() || self.threshold <= 0.0 || self.threshold > 0.5 {
            return Err(LlmRouterError::InvalidState(
                "XTC threshold must be within (0.0, 0.5]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Comprehensive validated `llama.cpp` sampling parameter specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SamplingParams {
    pub temperature: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub min_p: f32,
    pub typical_p: f32,
    pub tfs_z: f32,
    pub repeat_penalty: f32,
    pub repeat_last_n: i32,
    pub presence_penalty: f32,
    pub frequency_penalty: f32,
    pub mirostat: MirostatMode,
    pub mirostat_tau: f32,
    pub mirostat_eta: f32,
    pub dry: DryPenaltyConfig,
    pub xtc: XtcConfig,
    /// Token ID -> additive logit bias within `[-100.0, 100.0]`.
    pub logit_bias: BTreeMap<u32, f32>,
    pub seed: Option<u64>,
    pub sampler_order: Vec<SamplerStage>,
}

impl Default for SamplingParams {
    fn default() -> Self {
        Self::from_preset(SamplingPreset::DeterministicCode)
    }
}

impl SamplingParams {
    /// Constructs calibrated parameters for a specific agentic or editor task preset.
    #[must_use]
    pub fn from_preset(preset: SamplingPreset) -> Self {
        let base_order = vec![
            SamplerStage::Dry,
            SamplerStage::TopK,
            SamplerStage::TfsZ,
            SamplerStage::TypicalP,
            SamplerStage::TopP,
            SamplerStage::MinP,
            SamplerStage::Xtc,
            SamplerStage::Temperature,
        ];

        match preset {
            SamplingPreset::DeterministicCode => Self {
                temperature: 0.1,
                top_k: 32,
                top_p: 0.95,
                min_p: 0.05,
                typical_p: 1.0,
                tfs_z: 1.0,
                repeat_penalty: 1.05,
                repeat_last_n: 128,
                presence_penalty: 0.0,
                frequency_penalty: 0.0,
                mirostat: MirostatMode::Disabled,
                mirostat_tau: 5.0,
                mirostat_eta: 0.1,
                dry: DryPenaltyConfig::default(),
                xtc: XtcConfig::default(),
                logit_bias: BTreeMap::new(),
                seed: Some(42),
                sampler_order: base_order,
            },
            SamplingPreset::FimCompletion => Self {
                temperature: 0.15,
                top_k: 24,
                top_p: 0.9,
                min_p: 0.08,
                typical_p: 1.0,
                tfs_z: 1.0,
                repeat_penalty: 1.03,
                repeat_last_n: 64,
                presence_penalty: 0.0,
                frequency_penalty: 0.0,
                mirostat: MirostatMode::Disabled,
                mirostat_tau: 5.0,
                mirostat_eta: 0.1,
                dry: DryPenaltyConfig {
                    multiplier: 0.4,
                    penalty_last_n: 128,
                    ..DryPenaltyConfig::default()
                },
                xtc: XtcConfig::default(),
                logit_bias: BTreeMap::new(),
                seed: None,
                sampler_order: base_order,
            },
            SamplingPreset::BalancedChat => Self {
                temperature: 0.55,
                top_k: 40,
                top_p: 0.92,
                min_p: 0.05,
                typical_p: 1.0,
                tfs_z: 1.0,
                repeat_penalty: 1.08,
                repeat_last_n: 256,
                presence_penalty: 0.1,
                frequency_penalty: 0.05,
                mirostat: MirostatMode::Disabled,
                mirostat_tau: 5.0,
                mirostat_eta: 0.1,
                dry: DryPenaltyConfig {
                    multiplier: 0.8,
                    penalty_last_n: 512,
                    ..DryPenaltyConfig::default()
                },
                xtc: XtcConfig::default(),
                logit_bias: BTreeMap::new(),
                seed: None,
                sampler_order: base_order,
            },
            SamplingPreset::CreativeExploration => Self {
                temperature: 0.85,
                top_k: 80,
                top_p: 0.96,
                min_p: 0.02,
                typical_p: 0.95,
                tfs_z: 1.0,
                repeat_penalty: 1.1,
                repeat_last_n: 512,
                presence_penalty: 0.2,
                frequency_penalty: 0.1,
                mirostat: MirostatMode::Disabled,
                mirostat_tau: 5.0,
                mirostat_eta: 0.1,
                dry: DryPenaltyConfig {
                    multiplier: 0.8,
                    penalty_last_n: 512,
                    ..DryPenaltyConfig::default()
                },
                xtc: XtcConfig {
                    probability: 0.1,
                    threshold: 0.1,
                },
                logit_bias: BTreeMap::new(),
                seed: None,
                sampler_order: base_order,
            },
            SamplingPreset::JsonGrammar => Self {
                temperature: 0.0,
                top_k: 1,
                top_p: 1.0,
                min_p: 0.0,
                typical_p: 1.0,
                tfs_z: 1.0,
                repeat_penalty: 1.0,
                repeat_last_n: 64,
                presence_penalty: 0.0,
                frequency_penalty: 0.0,
                mirostat: MirostatMode::Disabled,
                mirostat_tau: 5.0,
                mirostat_eta: 0.1,
                dry: DryPenaltyConfig::default(),
                xtc: XtcConfig::default(),
                logit_bias: BTreeMap::new(),
                seed: Some(0),
                sampler_order: base_order,
            },
        }
    }

    /// Validates all sampling invariants, Mirostat ranges, DRY/XTC configs, and logit biases.
    pub fn validate(&self) -> Result<()> {
        self.to_core_sampling().validate()?;

        if !self.typical_p.is_finite() || self.typical_p <= 0.0 || self.typical_p > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling typical_p must be within (0.0, 1.0]".to_owned(),
            ));
        }
        if !self.tfs_z.is_finite() || self.tfs_z <= 0.0 || self.tfs_z > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling tfs_z must be within (0.0, 1.0]".to_owned(),
            ));
        }
        if self.repeat_last_n < -1 {
            return Err(LlmRouterError::InvalidState(
                "sampling repeat_last_n must be >= -1".to_owned(),
            ));
        }
        if !self.presence_penalty.is_finite()
            || self.presence_penalty < -2.0
            || self.presence_penalty > 2.0
        {
            return Err(LlmRouterError::InvalidState(
                "sampling presence_penalty must be within [-2.0, 2.0]".to_owned(),
            ));
        }
        if !self.frequency_penalty.is_finite()
            || self.frequency_penalty < -2.0
            || self.frequency_penalty > 2.0
        {
            return Err(LlmRouterError::InvalidState(
                "sampling frequency_penalty must be within [-2.0, 2.0]".to_owned(),
            ));
        }
        if !self.mirostat_tau.is_finite() || self.mirostat_tau <= 0.0 || self.mirostat_tau > 20.0 {
            return Err(LlmRouterError::InvalidState(
                "mirostat_tau must be within (0.0, 20.0]".to_owned(),
            ));
        }
        if !self.mirostat_eta.is_finite() || self.mirostat_eta <= 0.0 || self.mirostat_eta > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "mirostat_eta must be within (0.0, 1.0]".to_owned(),
            ));
        }

        self.dry.validate()?;
        self.xtc.validate()?;

        for (&token_id, &bias) in &self.logit_bias {
            if !bias.is_finite() || bias < -100.0 || bias > 100.0 {
                return Err(LlmRouterError::InvalidState(format!(
                    "logit_bias for token {token_id} must be finite within [-100.0, 100.0]"
                )));
            }
        }

        if self.sampler_order.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "sampler_order must contain at least one stage".to_owned(),
            ));
        }
        let mut seen = BTreeSet::new();
        for stage in &self.sampler_order {
            if !seen.insert(*stage) {
                return Err(LlmRouterError::InvalidState(format!(
                    "duplicate sampler stage in sampler_order: {stage:?}"
                )));
            }
        }

        Ok(())
    }

    /// Inserts or updates a token-level additive logit bias after bounds checking.
    pub fn set_logit_bias(&mut self, token_id: u32, bias: f32) -> Result<()> {
        if !bias.is_finite() || bias < -100.0 || bias > 100.0 {
            return Err(LlmRouterError::InvalidState(
                "logit bias must be finite and within [-100.0, 100.0]".to_owned(),
            ));
        }
        self.logit_bias.insert(token_id, bias);
        Ok(())
    }

    /// Projects core sampling subset into [`LlamaCppSampling`] for `/completion`.
    #[must_use]
    pub fn to_core_sampling(&self) -> LlamaCppSampling {
        LlamaCppSampling {
            temperature: self.temperature,
            top_k: self.top_k,
            top_p: self.top_p,
            min_p: self.min_p,
            repeat_penalty: self.repeat_penalty,
            seed: self.seed,
        }
    }

    /// Renders a `llama-server`-compatible JSON object containing all active sampling keys.
    pub fn to_llama_server_json(&self) -> Result<Value> {
        self.validate()?;
        let mut map = Map::new();
        map.insert("temperature".to_owned(), json!(self.temperature));
        map.insert("top_k".to_owned(), json!(self.top_k));
        map.insert("top_p".to_owned(), json!(self.top_p));
        map.insert("min_p".to_owned(), json!(self.min_p));
        map.insert("typical_p".to_owned(), json!(self.typical_p));
        map.insert("tfs_z".to_owned(), json!(self.tfs_z));
        map.insert("repeat_penalty".to_owned(), json!(self.repeat_penalty));
        map.insert("repeat_last_n".to_owned(), json!(self.repeat_last_n));
        map.insert("presence_penalty".to_owned(), json!(self.presence_penalty));
        map.insert("frequency_penalty".to_owned(), json!(self.frequency_penalty));
        map.insert("mirostat".to_owned(), json!(self.mirostat.as_wire_int()));
        if self.mirostat != MirostatMode::Disabled {
            map.insert("mirostat_tau".to_owned(), json!(self.mirostat_tau));
            map.insert("mirostat_eta".to_owned(), json!(self.mirostat_eta));
        }
        if self.dry.multiplier > 0.0 {
            map.insert("dry_multiplier".to_owned(), json!(self.dry.multiplier));
            map.insert("dry_base".to_owned(), json!(self.dry.base));
            map.insert("dry_allowed_length".to_owned(), json!(self.dry.allowed_length));
            map.insert("dry_penalty_last_n".to_owned(), json!(self.dry.penalty_last_n));
            map.insert(
                "dry_sequence_breakers".to_owned(),
                json!(self.dry.sequence_breakers),
            );
        }
        if self.xtc.probability > 0.0 {
            map.insert("xtc_probability".to_owned(), json!(self.xtc.probability));
            map.insert("xtc_threshold".to_owned(), json!(self.xtc.threshold));
        }
        if !self.logit_bias.is_empty() {
            let bias_pairs: Vec<Value> = self
                .logit_bias
                .iter()
                .map(|(tok, bias)| json!([tok, bias]))
                .collect();
            map.insert("logit_bias".to_owned(), Value::Array(bias_pairs));
        }
        if let Some(seed) = self.seed {
            map.insert("seed".to_owned(), json!(seed));
        }
        map.insert("samplers".to_owned(), json!(self.sampler_order));

        debug!(
            target: "llm_router",
            temperature = self.temperature,
            top_k = self.top_k,
            mirostat = self.mirostat.as_wire_int(),
            "projected llama.cpp sampling parameters"
        );
        Ok(Value::Object(map))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_validate_and_serialize_cleanly() -> Result<()> {
        let presets = [
            SamplingPreset::DeterministicCode,
            SamplingPreset::FimCompletion,
            SamplingPreset::BalancedChat,
            SamplingPreset::CreativeExploration,
            SamplingPreset::JsonGrammar,
        ];
        for preset in presets {
            let params = SamplingParams::from_preset(preset);
            params.validate()?;
            let json = params.to_llama_server_json()?;
            assert!(json.get("temperature").is_some());
            assert!(json.get("samplers").is_some());
        }
        Ok(())
    }

    #[test]
    fn rejects_invalid_dry_and_duplicate_sampler_stages() {
        let mut bad_dry = SamplingParams::default();
        bad_dry.dry.base = 0.5;
        assert!(bad_dry.validate().is_err());

        let mut dup_stages = SamplingParams::default();
        dup_stages.sampler_order.push(SamplerStage::TopK);
        assert!(dup_stages.validate().is_err());

        let mut bad_bias = SamplingParams::default();
        assert!(bad_bias.set_logit_bias(128009, 150.0).is_err());
    }

    #[test]
    fn logit_bias_and_mirostat_appear_in_wire_json_when_enabled() -> Result<()> {
        let mut params = SamplingParams::from_preset(SamplingPreset::BalancedChat);
        params.mirostat = MirostatMode::MirostatV2;
        params.set_logit_bias(128001, -100.0)?;
        let json = params.to_llama_server_json()?;
        assert_eq!(json.get("mirostat"), Some(&json!(2)));
        assert!(json.get("mirostat_tau").is_some());
        assert_eq!(json.get("logit_bias"), Some(&json!([[128001, -100.0]])));
        Ok(())
    }
}
