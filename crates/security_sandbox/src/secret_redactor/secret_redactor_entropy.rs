//! Module `security_sandbox::secret_redactor::secret_redactor_entropy`.
//!
//! Domain responsibility: alphabet-classified Shannon entropy calculator and
//! false-positive-filtered token scanner for secret redaction.

use crate::error::{Result, SecuritySandboxError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::debug;

/// Character-set classification guiding entropy cutoffs per token shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlphabetClass {
    Hex,
    Base64,
    Base64Url,
    AlnumMixed,
    AsciiPrintable,
    LowVariance,
}

/// Per-alphabet entropy and minimum-length policy for secret detection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EntropyBandThresholds {
    pub hex_min_entropy: f64,
    pub hex_min_len: usize,
    pub base64_min_entropy: f64,
    pub base64_min_len: usize,
    pub general_min_entropy: f64,
    pub general_min_len: usize,
    pub min_effective_bits: f64,
}

impl Default for EntropyBandThresholds {
    fn default() -> Self {
        Self {
            hex_min_entropy: 3.1,
            hex_min_len: 32,
            base64_min_entropy: 4.3,
            base64_min_len: 20,
            general_min_entropy: 4.1,
            general_min_len: 24,
            min_effective_bits: 84.0,
        }
    }
}

impl EntropyBandThresholds {
    /// Validates finite positive entropy thresholds.
    pub fn validate(&self) -> Result<()> {
        let values = [
            self.hex_min_entropy,
            self.base64_min_entropy,
            self.general_min_entropy,
            self.min_effective_bits,
        ];
        if values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err(SecuritySandboxError::InvalidState(
                "entropy thresholds must be finite and positive".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Detailed measurement produced for an inspected token slice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntropyCandidate {
    pub byte_start: usize,
    pub byte_end: usize,
    pub token_len: usize,
    pub entropy_bits_per_char: f64,
    pub effective_bits: f64,
    pub alphabet_class: AlphabetClass,
    pub flagged: bool,
}

/// Alphabet-aware Shannon entropy scanner avoiding common code/path false positives.
#[derive(Debug, Clone)]
pub struct EntropyAnalyzer {
    thresholds: EntropyBandThresholds,
    ignore_uuid_literals: bool,
}

impl Default for EntropyAnalyzer {
    fn default() -> Self {
        Self {
            thresholds: EntropyBandThresholds::default(),
            ignore_uuid_literals: true,
        }
    }
}

impl EntropyAnalyzer {
    /// Constructs a validated entropy analyzer.
    pub fn new(thresholds: EntropyBandThresholds, ignore_uuid_literals: bool) -> Result<Self> {
        thresholds.validate()?;
        Ok(Self {
            thresholds,
            ignore_uuid_literals,
        })
    }

    /// Evaluates a single isolated token against alphabet-specific entropy rules.
    #[must_use]
    pub fn evaluate_token(&self, token: &str, byte_start: usize) -> EntropyCandidate {
        let trimmed = trim_wrapper_punct(token);
        let char_count = trimmed.chars().count();
        let alphabet_class = classify_alphabet(trimmed);
        let entropy = shannon_entropy_bits(trimmed);
        let effective_bits = entropy * (char_count as f64);

        let suppressed = trimmed.is_empty()
            || looks_like_code_or_url(trimmed)
            || (self.ignore_uuid_literals && looks_like_uuid(trimmed));

        let threshold_hit = match alphabet_class {
            AlphabetClass::Hex => {
                char_count >= self.thresholds.hex_min_len
                    && entropy >= self.thresholds.hex_min_entropy
            }
            AlphabetClass::Base64 | AlphabetClass::Base64Url => {
                char_count >= self.thresholds.base64_min_len
                    && entropy >= self.thresholds.base64_min_entropy
            }
            AlphabetClass::AlnumMixed | AlphabetClass::AsciiPrintable => {
                char_count >= self.thresholds.general_min_len
                    && entropy >= self.thresholds.general_min_entropy
            }
            AlphabetClass::LowVariance => false,
        };

        let flagged =
            !suppressed && threshold_hit && effective_bits >= self.thresholds.min_effective_bits;

        EntropyCandidate {
            byte_start,
            byte_end: byte_start + token.len(),
            token_len: char_count,
            entropy_bits_per_char: entropy,
            effective_bits,
            alphabet_class,
            flagged,
        }
    }

    /// Scans `text` for whitespace/delimiter-separated tokens and returns flagged candidates.
    #[must_use]
    pub fn scan_flagged(&self, text: &str) -> Vec<EntropyCandidate> {
        let mut results = Vec::new();
        for (start, token) in iter_candidate_tokens(text) {
            let candidate = self.evaluate_token(token, start);
            if candidate.flagged {
                results.push(candidate);
            }
        }
        debug!(
            target: "security_sandbox",
            input_bytes = text.len(),
            flagged = results.len(),
            "entropy scan completed"
        );
        results
    }
}

/// Computes exact base-2 Shannon entropy in bits per Unicode scalar value.
#[must_use]
pub fn shannon_entropy_bits(sample: &str) -> f64 {
    if sample.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut total = 0usize;
    for ch in sample.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }
    let denom = total as f64;
    counts
        .into_values()
        .map(|count| {
            let p = (count as f64) / denom;
            -p * p.log2()
        })
        .sum()
}

/// Classifies the character alphabet of `token`.
#[must_use]
pub fn classify_alphabet(token: &str) -> AlphabetClass {
    if token.len() < 4 {
        return AlphabetClass::LowVariance;
    }
    let mut unique = HashMap::<char, usize>::new();
    let mut all_hex = true;
    let mut all_base64 = true;
    let mut all_base64_url = true;
    let mut all_alnum = true;

    for ch in token.chars() {
        *unique.entry(ch).or_insert(0) += 1;
        if !ch.is_ascii_hexdigit() {
            all_hex = false;
        }
        if !(ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=')) {
            all_base64 = false;
        }
        if !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '=')) {
            all_base64_url = false;
        }
        if !ch.is_ascii_alphanumeric() {
            all_alnum = false;
        }
    }

    if unique.len() <= 2 {
        return AlphabetClass::LowVariance;
    }
    if all_hex {
        AlphabetClass::Hex
    } else if all_base64 && !all_alnum {
        AlphabetClass::Base64
    } else if all_base64_url && !all_alnum {
        AlphabetClass::Base64Url
    } else if all_alnum {
        AlphabetClass::AlnumMixed
    } else {
        AlphabetClass::AsciiPrintable
    }
}

fn trim_wrapper_punct(token: &str) -> &str {
    token.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']'))
}

fn looks_like_code_or_url(token: &str) -> bool {
    token.starts_with("http://")
        || token.starts_with("https://")
        || token.contains("://")
        || token.contains("::")
        || (token.contains('/') && token.ends_with(".rs"))
        || token.starts_with("crates/")
}

fn looks_like_uuid(token: &str) -> bool {
    if token.len() != 36 {
        return false;
    }
    for (idx, ch) in token.char_indices() {
        let should_dash = matches!(idx, 8 | 13 | 18 | 23);
        if should_dash {
            if ch != '-' {
                return false;
            }
        } else if !ch.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn iter_candidate_tokens(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;

    for (idx, ch) in text.char_indices() {
        let is_delim = ch.is_whitespace() || matches!(ch, '=' | ':' | ',' | ';');
        if is_delim {
            if let Some(s) = start.take() {
                out.push((s, &text[s..idx]));
            }
        } else if start.is_none() {
            start = Some(idx);
        }
    }
    if let Some(s) = start {
        out.push((s, &text[s..]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_high_entropy_hex_and_base64_while_ignoring_uuids_and_paths() -> Result<()> {
        let analyzer = EntropyAnalyzer::new(EntropyBandThresholds::default(), true)?;
        let sample = "api_token=a9F3mK7pQ2xZ8vR4wN1tY6bC0dH5jL9sE \
                      hex_key=4f8a9c12e7b305d6a491f28c7b6e3d0a \
                      id=550e8400-e29b-41d4-a716-446655440000 \
                      file=crates/security_sandbox/src/path_jail/path_jail_symlink.rs";
        let flagged = analyzer.scan_flagged(sample);
        assert_eq!(flagged.len(), 2);
        assert_eq!(flagged[0].alphabet_class, AlphabetClass::AlnumMixed);
        assert_eq!(flagged[1].alphabet_class, AlphabetClass::Hex);
        Ok(())
    }

    #[test]
    fn suppresses_low_variance_and_short_tokens() {
        let analyzer = EntropyAnalyzer::default();
        let rep = analyzer.evaluate_token("aaaaaaaaaaaaaaaaaaaaaaaaaaaa", 0);
        assert_eq!(rep.alphabet_class, AlphabetClass::LowVariance);
        assert!(!rep.flagged);

        let short = analyzer.evaluate_token("abc123", 0);
        assert!(!short.flagged);
    }
}
