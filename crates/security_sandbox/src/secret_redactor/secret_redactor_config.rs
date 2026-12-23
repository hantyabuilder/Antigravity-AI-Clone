//! Module `security_sandbox::secret_redactor::secret_redactor_config`.
//!
//! Domain responsibility: configurable redaction masking modes, custom token
//! prefix rules, allowlists, and egress scanning scope policies for
//! `security_sandbox::secret_redactor`.

use crate::error::{Result, SecuritySandboxError};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tracing::debug;

/// Controls how matched secrets are masked inside sanitized output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedactionMaskMode {
    /// Replaces the entire secret with `[REDACTED]`.
    FixedTag,
    /// Preserves a tiny prefix (e.g. `sk-***`) for debugging key identity safely.
    PreservePrefix { visible_chars: usize },
    /// Emits a deterministic non-reversible tag `[REDACTED:<fnv1a8>]`.
    StableHashTag,
}

/// Custom prefix-based credential detection rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSecretRule {
    pub rule_id: String,
    pub prefix: String,
    pub min_len: usize,
    pub case_sensitive: bool,
}

/// Scope toggles bounding where and how aggressively redaction runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactorScopePolicy {
    pub scan_env_values: bool,
    pub scan_cli_args: bool,
    pub scan_tool_outputs: bool,
    pub max_scan_bytes: usize,
    pub allowlisted_literals: HashSet<String>,
}

impl Default for RedactorScopePolicy {
    fn default() -> Self {
        Self {
            scan_env_values: true,
            scan_cli_args: true,
            scan_tool_outputs: true,
            max_scan_bytes: 2 * 1024 * 1024,
            allowlisted_literals: HashSet::new(),
        }
    }
}

/// Complete configuration for secret detection and masking before LLM or trace egress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SecretRedactorConfig {
    pub mask_mode: RedactionMaskMode,
    pub entropy_threshold: f64,
    pub min_entropy_token_len: usize,
    pub enable_pem_scrubbing: bool,
    pub enable_builtin_prefixes: bool,
    pub custom_rules: Vec<CustomSecretRule>,
    pub scope: RedactorScopePolicy,
}

impl Default for SecretRedactorConfig {
    fn default() -> Self {
        Self {
            mask_mode: RedactionMaskMode::FixedTag,
            entropy_threshold: 4.2,
            min_entropy_token_len: 24,
            enable_pem_scrubbing: true,
            enable_builtin_prefixes: true,
            custom_rules: Vec::new(),
            scope: RedactorScopePolicy::default(),
        }
    }
}

impl SecretRedactorConfig {
    /// Validates threshold ranges, custom rule invariants, and scan bounds.
    pub fn validate(&self) -> Result<()> {
        if !self.entropy_threshold.is_finite()
            || self.entropy_threshold < 1.0
            || self.entropy_threshold > 8.0
        {
            return Err(SecuritySandboxError::InvalidState(
                "entropy_threshold must be finite within [1.0, 8.0]".to_owned(),
            ));
        }
        if self.min_entropy_token_len < 8 {
            return Err(SecuritySandboxError::InvalidState(
                "min_entropy_token_len must be at least 8".to_owned(),
            ));
        }
        if self.scope.max_scan_bytes == 0 {
            return Err(SecuritySandboxError::InvalidState(
                "max_scan_bytes must be greater than zero".to_owned(),
            ));
        }
        if let RedactionMaskMode::PreservePrefix { visible_chars } = self.mask_mode {
            if visible_chars > 6 {
                return Err(SecuritySandboxError::InvalidState(
                    "PreservePrefix visible_chars cannot exceed 6 characters".to_owned(),
                ));
            }
        }
        for rule in &self.custom_rules {
            if rule.rule_id.trim().is_empty() || rule.prefix.is_empty() {
                return Err(SecuritySandboxError::InvalidState(
                    "custom secret rules require non-empty rule_id and prefix".to_owned(),
                ));
            }
            if rule.min_len < rule.prefix.len() {
                return Err(SecuritySandboxError::InvalidState(format!(
                    "custom rule '{}' min_len ({}) cannot be shorter than prefix length ({})",
                    rule.rule_id,
                    rule.min_len,
                    rule.prefix.len()
                )));
            }
        }
        Ok(())
    }

    /// Formats a masked placeholder for `secret` according to `mask_mode`.
    #[must_use]
    pub fn format_mask(&self, secret: &str) -> String {
        match self.mask_mode {
            RedactionMaskMode::FixedTag => "[REDACTED]".to_owned(),
            RedactionMaskMode::PreservePrefix { visible_chars } => {
                let prefix: String = secret.chars().take(visible_chars).collect();
                format!("{prefix}***[REDACTED]")
            }
            RedactionMaskMode::StableHashTag => {
                let mut hash: u32 = 0x811c_9dc5;
                for byte in secret.as_bytes() {
                    hash ^= u32::from(*byte);
                    hash = hash.wrapping_mul(0x0100_0193);
                }
                format!("[REDACTED:{hash:08x}]")
            }
        }
    }

    /// Checks whether `token` matches an explicit non-secret allowlist entry.
    #[must_use]
    pub fn is_allowlisted(&self, token: &str) -> bool {
        self.scope.allowlisted_literals.contains(token)
    }

    /// Finds the first matching [`CustomSecretRule`] for `token`, if any.
    #[must_use]
    pub fn match_custom_rule(&self, token: &str) -> Option<&CustomSecretRule> {
        self.custom_rules.iter().find(|rule| {
            if token.len() < rule.min_len {
                return false;
            }
            if rule.case_sensitive {
                token.starts_with(&rule.prefix)
            } else {
                let lower_tok = token.to_ascii_lowercase();
                let lower_pre = rule.prefix.to_ascii_lowercase();
                lower_tok.starts_with(&lower_pre)
            }
        })
    }
}

/// Fluent builder for [`SecretRedactorConfig`].
#[derive(Debug, Clone)]
pub struct SecretRedactorConfigBuilder {
    config: SecretRedactorConfig,
}

impl Default for SecretRedactorConfigBuilder {
    fn default() -> Self {
        Self {
            config: SecretRedactorConfig::default(),
        }
    }
}

impl SecretRedactorConfigBuilder {
    /// Starts from [`SecretRedactorConfig::default`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects redaction masking mode.
    pub fn mask_mode(&mut self, mode: RedactionMaskMode) -> &mut Self {
        self.config.mask_mode = mode;
        self
    }

    /// Overrides Shannon entropy cutoff and minimum length.
    pub fn entropy_policy(&mut self, threshold: f64, min_len: usize) -> &mut Self {
        self.config.entropy_threshold = threshold;
        self.config.min_entropy_token_len = min_len;
        self
    }

    /// Registers a custom prefix rule.
    pub fn push_custom_rule(&mut self, rule: CustomSecretRule) -> &mut Self {
        self.config.custom_rules.push(rule);
        self
    }

    /// Adds a known benign literal (e.g. a deterministic test fixture ID) to the allowlist.
    pub fn allowlist_literal(&mut self, literal: impl Into<String>) -> &mut Self {
        self.config.scope.allowlisted_literals.insert(literal.into());
        self
    }

    /// Validates invariants and returns [`SecretRedactorConfig`].
    pub fn build(self) -> Result<SecretRedactorConfig> {
        self.config.validate()?;
        debug!(
            target: "security_sandbox",
            custom_rules = self.config.custom_rules.len(),
            allowlisted = self.config.scope.allowlisted_literals.len(),
            "built SecretRedactorConfig"
        );
        Ok(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_custom_rules_and_formats_masks() -> Result<()> {
        let mut builder = SecretRedactorConfigBuilder::new();
        builder
            .mask_mode(RedactionMaskMode::PreservePrefix { visible_chars: 4 })
            .push_custom_rule(CustomSecretRule {
                rule_id: "internal_pat".to_owned(),
                prefix: "ag_pat_".to_owned(),
                min_len: 16,
                case_sensitive: true,
            })
            .allowlist_literal("ag_pat_dummy_fixture_0000");

        let cfg = builder.build()?;
        assert_eq!(cfg.format_mask("ag_pat_secret999999"), "ag_p***[REDACTED]");
        assert!(cfg.match_custom_rule("ag_pat_secret999999").is_some());
        assert!(cfg.is_allowlisted("ag_pat_dummy_fixture_0000"));
        Ok(())
    }

    #[test]
    fn rejects_excessive_visible_prefix_or_invalid_entropy() {
        let mut bad_mask = SecretRedactorConfigBuilder::new();
        bad_mask.mask_mode(RedactionMaskMode::PreservePrefix { visible_chars: 12 });
        assert!(bad_mask.build().is_err());

        let mut bad_entropy = SecretRedactorConfigBuilder::new();
        bad_entropy.entropy_policy(9.5, 24);
        assert!(bad_entropy.build().is_err());
    }
}
