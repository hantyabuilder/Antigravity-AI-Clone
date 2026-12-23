//! Module `llm_router::anthropic::version_header`.
//!
//! Domain responsibility: constructing and validating `anthropic-version` and
//! `anthropic-beta` HTTP headers (extended caching, interleaved thinking,
//! token-efficient tool schemas) sent to the Anthropic Messages API.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::{LlmRouterError, Result};

/// Canonical `anthropic-version` header constant currently targeted by `llm_router`.
pub const ANTHROPIC_API_VERSION_2023_06_01: &str = "2023-06-01";

/// Supported `anthropic-beta` feature flags negotiated on Messages API calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnthropicBetaFlag {
    PromptCaching20240731,
    ExtendedCacheTtl20250411,
    InterleavedThinking20250514,
    TokenEfficientTools20250219,
}

impl AnthropicBetaFlag {
    /// Returns the exact header token expected by Anthropic edge gateways.
    #[must_use]
    pub const fn wire_token(self) -> &'static str {
        match self {
            Self::PromptCaching20240731 => "prompt-caching-2024-07-31",
            Self::ExtendedCacheTtl20250411 => "extended-cache-ttl-2025-04-11",
            Self::InterleavedThinking20250514 => "interleaved-thinking-2025-05-14",
            Self::TokenEfficientTools20250219 => "token-efficient-tools-2025-02-19",
        }
    }
}

/// Validated Anthropic API version and beta header specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnthropicHeadersSpec {
    pub api_version: String,
    pub beta_flags: BTreeSet<AnthropicBetaFlag>,
}

impl Default for AnthropicHeadersSpec {
    fn default() -> Self {
        let mut beta_flags = BTreeSet::new();
        beta_flags.insert(AnthropicBetaFlag::PromptCaching20240731);
        Self {
            api_version: ANTHROPIC_API_VERSION_2023_06_01.to_owned(),
            beta_flags,
        }
    }
}

impl AnthropicHeadersSpec {
    /// Validates non-empty `YYYY-MM-DD` version formatting and emits `(name, value)` header pairs.
    pub fn to_header_pairs(&self) -> Result<Vec<(&'static str, String)>> {
        validate_api_version(&self.api_version)?;
        let mut headers = vec![("anthropic-version", self.api_version.clone())];
        if !self.beta_flags.is_empty() {
            let joined = self
                .beta_flags
                .iter()
                .map(|flag| flag.wire_token())
                .collect::<Vec<_>>()
                .join(",");
            headers.push(("anthropic-beta", joined));
        }
        Ok(headers)
    }
}

fn validate_api_version(version: &str) -> Result<()> {
    let bytes = version.as_bytes();
    let valid_len = bytes.len() == 10;
    let valid_dashes = valid_len && bytes[4] == b'-' && bytes[7] == b'-';
    let valid_digits = valid_len
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    if !valid_dashes || !valid_digits {
        return Err(LlmRouterError::InvalidState(format!(
            "invalid anthropic-version '{version}': expected YYYY-MM-DD"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_version_and_comma_joined_beta_headers() {
        let mut spec = AnthropicHeadersSpec::default();
        spec.beta_flags.insert(AnthropicBetaFlag::ExtendedCacheTtl20250411);
        let pairs = spec.to_header_pairs().ok();
        assert!(pairs.is_some());
        if let Some(headers) = pairs {
            assert_eq!(headers[0], ("anthropic-version", "2023-06-01".to_owned()));
            assert!(headers[1].1.contains("prompt-caching-2024-07-31"));
            assert!(headers[1].1.contains("extended-cache-ttl-2025-04-11"));
        }
    }

    #[test]
    fn rejects_malformed_version_dates() {
        let spec = AnthropicHeadersSpec {
            api_version: "v2".to_owned(),
            beta_flags: BTreeSet::new(),
        };
        assert!(spec.to_header_pairs().is_err());
    }
}
