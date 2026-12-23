//! Shannon entropy and pattern-based secret redactor for agent logs and prompts.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Known credential prefixes scrubbed regardless of length-adjusted entropy.
const SECRET_PREFIXES: &[&str] = &[
    "sk-",
    "ghp_",
    "gho_",
    "github_pat_",
    "AKIA",
    "AIza",
    "xoxb-",
    "xoxp-",
];

/// Summary returned after scrubbing a text payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactionReport {
    pub sanitized_text: String,
    pub redacted_count: usize,
    pub matched_rules: Vec<String>,
}

/// Configuration controlling entropy thresholds and minimum token length.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RedactorConfig {
    /// Minimum Shannon entropy in bits/char triggering redaction.
    pub entropy_threshold: f64,
    /// Minimum contiguous token length inspected for entropy.
    pub min_token_len: usize,
}

impl Default for RedactorConfig {
    fn default() -> Self {
        Self {
            entropy_threshold: 4.2,
            min_token_len: 24,
        }
    }
}

/// Scrubs credentials, private key blocks, and high-entropy secrets before egress.
#[derive(Debug, Clone)]
pub struct SecretRedactorFilter {
    config: RedactorConfig,
}

impl Default for SecretRedactorFilter {
    fn default() -> Self {
        Self::new(RedactorConfig::default())
    }
}

impl SecretRedactorFilter {
    /// Creates a new secret redactor using `config`.
    #[must_use]
    pub fn new(config: RedactorConfig) -> Self {
        Self { config }
    }

    /// Scans `input` and replaces detected credentials with `[REDACTED]`.
    #[must_use]
    pub fn redact(&self, input: &str) -> RedactionReport {
        let mut sanitized = input.to_owned();
        let mut redacted_count = 0usize;
        let mut matched_rules = Vec::new();

        // 1. Scrub PEM private key blocks end-to-end.
        while let Some(start) = sanitized.find("-----BEGIN ") {
            let end_marker = "-----END ";
            let Some(rel_end) = sanitized[start..].find(end_marker) else {
                break;
            };
            let after_end_label = start + rel_end;
            let tail_close = sanitized[after_end_label..]
                .find("-----")
                .map_or(sanitized.len(), |offset| after_end_label + offset + 5);
            let close_pos = sanitized[tail_close..]
                .find("-----")
                .map_or(tail_close, |offset| tail_close + offset + 5);
            sanitized.replace_range(start..close_pos, "[REDACTED_PRIVATE_KEY]");
            redacted_count += 1;
            matched_rules.push("pem_private_key".to_owned());
        }

        // 2. Token-level prefix & Shannon entropy scrubbing.
        let mut output = String::with_capacity(sanitized.len());
        for token in split_preserving_whitespace(&sanitized) {
            if token.trim().is_empty() {
                output.push_str(token);
                continue;
            }
            let stripped = token.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '('));
            if let Some(prefix) = SECRET_PREFIXES.iter().find(|p| stripped.starts_with(*p) && stripped.len() >= 12) {
                output.push_str("[REDACTED_SECRET]");
                redacted_count += 1;
                matched_rules.push(format!("prefix:{prefix}"));
            } else if stripped.len() >= self.config.min_token_len
                && !looks_like_path_or_url(stripped)
                && shannon_entropy(stripped) >= self.config.entropy_threshold
            {
                output.push_str("[REDACTED_HIGH_ENTROPY]");
                redacted_count += 1;
                matched_rules.push("high_entropy".to_owned());
            } else {
                output.push_str(token);
            }
        }

        RedactionReport {
            sanitized_text: output,
            redacted_count,
            matched_rules,
        }
    }
}

/// Computes Shannon entropy in bits per character for `sample`.
#[must_use]
pub fn shannon_entropy(sample: &str) -> f64 {
    if sample.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut total = 0usize;
    for ch in sample.chars() {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }
    let total_f = total as f64;
    counts
        .into_values()
        .map(|count| {
            let p = count as f64 / total_f;
            -p * p.log2()
        })
        .sum()
}

fn looks_like_path_or_url(token: &str) -> bool {
    token.starts_with("http://")
        || token.starts_with("https://")
        || token.starts_with("crates/")
        || token.contains('/')
        || token.contains("::")
}

fn split_preserving_whitespace(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut last_ws: Option<bool> = None;

    for (idx, ch) in input.char_indices() {
        let is_ws = ch.is_whitespace();
        if last_ws.is_some_and(|prev| prev != is_ws) {
            parts.push(&input[start..idx]);
            start = idx;
        }
        last_ws = Some(is_ws);
    }
    if start < input.len() {
        parts.push(&input[start..]);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_prefixed_and_high_entropy_secrets_without_breaking_paths() {
        let filter = SecretRedactorFilter::default();
        let input = "key=sk-1234567890abcdef12345678 file=crates/editor_core/src/rope/buffer.rs";
        let report = filter.redact(input);
        assert!(report.redacted_count >= 1);
        assert!(report.sanitized_text.contains("crates/editor_core/src/rope/buffer.rs"));
        assert!(!report.sanitized_text.contains("1234567890abcdef"));
    }

    #[test]
    fn high_entropy_token_exceeds_threshold() {
        assert!(shannon_entropy("aB9xQ2mK7pL4zR8wN1vT6yJ3cF5hD0") > 4.2);
    }
}
