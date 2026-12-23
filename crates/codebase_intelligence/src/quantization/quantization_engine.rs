//! Scalar (int8) and binary (1-bit) embedding quantization for compact vector search.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{CodebaseIntelligenceError, Result};

/// Affine int8 quantized embedding representation offering ~4x compression over `f32`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuantizedScalarVector {
    pub dims: usize,
    pub min_val: f32,
    pub scale: f32,
    pub codes: Vec<u8>,
}

/// 1-bit sign-quantized embedding packed into `u64` words offering 32x compression over `f32`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizedBinaryVector {
    pub dims: usize,
    pub words: Vec<u64>,
}

/// Reconstruction accuracy diagnostics comparing an original embedding with its quantized copy.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantizationMetrics {
    pub mean_abs_error: f32,
    pub max_abs_error: f32,
    pub cosine_similarity: f32,
}

/// Stateless scalar and binary vector quantizer used by the hybrid retrieval index.
#[derive(Debug, Default, Clone, Copy)]
pub struct QuantizationEngine;

impl QuantizationEngine {
    /// Creates a new [`QuantizationEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Affine-quantizes an `f32` embedding into `u8` codes in `[0, 255]`.
    pub fn quantize_scalar(&self, values: &[f32]) -> Result<QuantizedScalarVector> {
        if values.is_empty() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "cannot quantize an empty embedding vector".to_owned(),
            ));
        }

        let mut min_val = f32::INFINITY;
        let mut max_val = f32::NEG_INFINITY;
        for &v in values {
            if !v.is_finite() {
                return Err(CodebaseIntelligenceError::InvalidState(
                    "embedding vector contains NaN or infinite component".to_owned(),
                ));
            }
            if v < min_val {
                min_val = v;
            }
            if v > max_val {
                max_val = v;
            }
        }

        let span = max_val - min_val;
        let scale = if span <= f32::EPSILON {
            1.0
        } else {
            span / 255.0
        };
        let codes: Vec<u8> = values
            .iter()
            .map(|&v| ((v - min_val) / scale).round().clamp(0.0, 255.0) as u8)
            .collect();

        debug!(
            target: "codebase_intelligence",
            dims = values.len(),
            scale,
            "scalar-quantized embedding"
        );
        Ok(QuantizedScalarVector {
            dims: values.len(),
            min_val,
            scale,
            codes,
        })
    }

    /// Reconstructs an approximate `f32` embedding from a [`QuantizedScalarVector`].
    #[must_use]
    pub fn dequantize_scalar(&self, quantized: &QuantizedScalarVector) -> Vec<f32> {
        quantized
            .codes
            .iter()
            .map(|&c| quantized.min_val + (c as f32) * quantized.scale)
            .collect()
    }

    /// Computes cosine similarity directly over two scalar-quantized vectors.
    pub fn cosine_scalar(
        &self,
        lhs: &QuantizedScalarVector,
        rhs: &QuantizedScalarVector,
    ) -> Result<f32> {
        if lhs.dims != rhs.dims || lhs.codes.len() != rhs.codes.len() {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "vector dimension mismatch: {} vs {}",
                lhs.dims, rhs.dims
            )));
        }
        let a = self.dequantize_scalar(lhs);
        let b = self.dequantize_scalar(rhs);
        Ok(cosine_f32(&a, &b))
    }

    /// Packs sign bits (`v >= 0.0 => 1`, else `0`) into 64-bit words for fast Hamming search.
    pub fn quantize_binary(&self, values: &[f32]) -> Result<QuantizedBinaryVector> {
        if values.is_empty() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "cannot binary-quantize an empty embedding vector".to_owned(),
            ));
        }
        let word_count = values.len().div_ceil(64);
        let mut words = vec![0u64; word_count];

        for (idx, &val) in values.iter().enumerate() {
            if !val.is_finite() {
                return Err(CodebaseIntelligenceError::InvalidState(
                    "embedding vector contains NaN or infinite component".to_owned(),
                ));
            }
            if val >= 0.0 {
                words[idx / 64] |= 1u64 << (idx % 64);
            }
        }

        Ok(QuantizedBinaryVector {
            dims: values.len(),
            words,
        })
    }

    /// Computes exact Hamming bit distance between two packed binary vectors.
    pub fn hamming_distance(
        &self,
        lhs: &QuantizedBinaryVector,
        rhs: &QuantizedBinaryVector,
    ) -> Result<u32> {
        if lhs.dims != rhs.dims || lhs.words.len() != rhs.words.len() {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "binary vector dimension mismatch: {} vs {}",
                lhs.dims, rhs.dims
            )));
        }
        let dist = lhs
            .words
            .iter()
            .zip(rhs.words.iter())
            .map(|(a, b)| (a ^ b).count_ones())
            .sum();
        Ok(dist)
    }

    /// Normalized similarity in `[0.0, 1.0]` derived from Hamming distance.
    pub fn binary_similarity(
        &self,
        lhs: &QuantizedBinaryVector,
        rhs: &QuantizedBinaryVector,
    ) -> Result<f32> {
        let dist = self.hamming_distance(lhs, rhs)?;
        Ok(1.0 - (dist as f32) / (lhs.dims as f32))
    }

    /// Measures scalar quantization fidelity against the original vector.
    pub fn evaluate_scalar_error(
        &self,
        original: &[f32],
        quantized: &QuantizedScalarVector,
    ) -> Result<QuantizationMetrics> {
        if original.len() != quantized.dims {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "dimension mismatch: {} vs {}",
                original.len(),
                quantized.dims
            )));
        }
        let recon = self.dequantize_scalar(quantized);
        let mut total_err = 0.0f32;
        let mut max_abs_error = 0.0f32;
        for (&a, &b) in original.iter().zip(recon.iter()) {
            let err = (a - b).abs();
            total_err += err;
            if err > max_abs_error {
                max_abs_error = err;
            }
        }
        Ok(QuantizationMetrics {
            mean_abs_error: total_err / (original.len() as f32),
            max_abs_error,
            cosine_similarity: cosine_f32(original, &recon),
        })
    }
}

fn cosine_f32(lhs: &[f32], rhs: &[f32]) -> f32 {
    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;
    for (&a, &b) in lhs.iter().zip(rhs.iter()) {
        dot += a * b;
        norm_a += a * a;
        norm_b += b * b;
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom <= f32::EPSILON {
        0.0
    } else {
        dot / denom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_and_binary_quantization_preserve_similarity() -> Result<()> {
        let engine = QuantizationEngine::new();
        let v1 = vec![0.9, -0.4, 0.2, 0.7, -0.8, 0.1, -0.3, 0.5];
        let v2 = vec![0.85, -0.35, 0.25, 0.65, -0.75, 0.12, -0.28, 0.48];
        let opp = vec![-0.9, 0.4, -0.2, -0.7, 0.8, -0.1, 0.3, -0.5];

        let q1 = engine.quantize_scalar(&v1)?;
        let q2 = engine.quantize_scalar(&v2)?;
        let metrics = engine.evaluate_scalar_error(&v1, &q1)?;
        assert!(metrics.cosine_similarity > 0.999);
        assert!(engine.cosine_scalar(&q1, &q2)? > 0.99);

        let b1 = engine.quantize_binary(&v1)?;
        let b2 = engine.quantize_binary(&v2)?;
        let b_opp = engine.quantize_binary(&opp)?;
        assert_eq!(engine.hamming_distance(&b1, &b2)?, 0);
        assert_eq!(engine.hamming_distance(&b1, &b_opp)?, 8);
        assert!((engine.binary_similarity(&b1, &b2)? - 1.0).abs() < 1e-6);
        Ok(())
    }
}
