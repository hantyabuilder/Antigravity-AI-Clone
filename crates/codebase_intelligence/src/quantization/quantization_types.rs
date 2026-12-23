//! Module `codebase_intelligence::quantization::quantization_types`.
//!
//! Domain responsibility: vector quantization scheme descriptors, memory-footprint
//! estimators, and calibration bounds for scalar int8 and 1-bit binary embeddings.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Supported compact storage schemes for semantic code embeddings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum QuantizationMode {
    /// Uncompressed 32-bit floats (4 bytes per dimension).
    Float32,
    /// Affine 8-bit integer quantization (~4x reduction vs `Float32`).
    #[default]
    ScalarInt8,
    /// 1-bit sign quantization packed into `u64` words (~32x reduction vs `Float32`).
    Binary1Bit,
}

impl QuantizationMode {
    /// Estimates storage bytes required for a single vector of `dims` dimensions.
    #[must_use]
    pub const fn bytes_per_vector(self, dims: usize) -> usize {
        match self {
            Self::Float32 => dims.saturating_mul(4),
            Self::ScalarInt8 => dims.saturating_add(8),
            Self::Binary1Bit => dims.div_ceil(64).saturating_mul(8),
        }
    }

    /// Theoretical compression ratio relative to raw `Float32`.
    #[must_use]
    pub fn compression_ratio(self, dims: usize) -> f64 {
        let raw = Self::Float32.bytes_per_vector(dims);
        let compact = self.bytes_per_vector(dims).max(1);
        (raw as f64) / (compact as f64)
    }
}

/// Configuration controlling vector quantization accuracy vs RAM budget.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizationPolicy {
    pub mode: QuantizationMode,
    pub expected_dims: usize,
    pub min_cosine_retention: f32,
    pub oversample_factor: usize,
}

impl Default for QuantizationPolicy {
    fn default() -> Self {
        Self {
            mode: QuantizationMode::ScalarInt8,
            expected_dims: 768,
            min_cosine_retention: 0.95,
            oversample_factor: 4,
        }
    }
}

impl QuantizationPolicy {
    /// Validates dimension counts, oversample multiplier, and retention threshold.
    pub fn validate(&self) -> Result<()> {
        if self.expected_dims == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "quantization expected_dims must be positive".to_owned(),
            ));
        }
        if self.oversample_factor == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "quantization oversample_factor must be positive".to_owned(),
            ));
        }
        if !self.min_cosine_retention.is_finite()
            || self.min_cosine_retention <= 0.0
            || self.min_cosine_retention > 1.0
        {
            return Err(CodebaseIntelligenceError::InvalidState(
                "min_cosine_retention must be finite within (0.0, 1.0]".to_owned(),
            ));
        }
        Ok(())
    }

    /// Estimates total index RAM in bytes for `vector_count` quantized vectors.
    #[must_use]
    pub const fn estimate_index_bytes(&self, vector_count: usize) -> usize {
        self.mode
            .bytes_per_vector(self.expected_dims)
            .saturating_mul(vector_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_compression_ratios_and_validates_policy() -> Result<()> {
        let policy = QuantizationPolicy::default();
        policy.validate()?;
        assert!(QuantizationMode::Binary1Bit.compression_ratio(768) > 25.0);
        assert_eq!(policy.estimate_index_bytes(100), (768 + 8) * 100);
        Ok(())
    }
}
