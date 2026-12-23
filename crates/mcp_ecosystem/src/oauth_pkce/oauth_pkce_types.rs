//! Module `mcp_ecosystem::oauth_pkce::oauth_pkce_types`.
//!
//! Domain responsibility: OAuth 2.1 PKCE client configuration with strict
//! transport URI guards, callback payload validation, token expiry/refresh
//! skew tracking, and authorization flow state descriptors.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// PKCE challenge transformation method (`S256` required by OAuth 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PkceChallengeMethod {
    #[default]
    S256,
}

/// Validated OAuth 2.1 client endpoint configuration for an MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthClientConfig {
    pub server_id: String,
    pub client_id: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub redirect_uri: String,
    pub scopes: Vec<String>,
    pub challenge_method: PkceChallengeMethod,
}

impl OAuthClientConfig {
    /// Validates required identifiers and enforces HTTPS (or loopback HTTP) endpoints.
    pub fn validate(&self) -> Result<()> {
        if self.server_id.trim().is_empty() || self.client_id.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "OAuth server_id and client_id cannot be empty".to_owned(),
            ));
        }
        if !is_secure_oauth_url(&self.authorization_endpoint) {
            return Err(McpEcosystemError::Protocol(format!(
                "unsafe authorization_endpoint '{}' (must use https:// or loopback http://)",
                self.authorization_endpoint
            )));
        }
        if !is_secure_oauth_url(&self.token_endpoint) {
            return Err(McpEcosystemError::Protocol(format!(
                "unsafe token_endpoint '{}' (must use https:// or loopback http://)",
                self.token_endpoint
            )));
        }
        if !is_loopback_redirect(&self.redirect_uri) {
            return Err(McpEcosystemError::Protocol(format!(
                "MCP desktop redirect_uri '{}' must bind localhost or 127.0.0.1",
                self.redirect_uri
            )));
        }
        Ok(())
    }
}

/// Parsed OAuth authorization callback query parameters received by the local listener.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthCallbackPayload {
    pub code: Option<String>,
    pub state: String,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

impl OAuthCallbackPayload {
    /// Extracts the authorization `code` or surfaces a typed OAuth error.
    pub fn validate_code(&self) -> Result<&str> {
        if let Some(err) = &self.error {
            let detail = self.error_description.as_deref().unwrap_or("none");
            return Err(McpEcosystemError::Protocol(format!(
                "OAuth authorization failed ({err}): {detail}"
            )));
        }
        if self.state.trim().is_empty() {
            return Err(McpEcosystemError::Protocol(
                "OAuth callback missing CSRF state parameter".to_owned(),
            ));
        }
        let code = self.code.as_deref().map(str::trim).unwrap_or("");
        if code.is_empty() {
            return Err(McpEcosystemError::Protocol(
                "OAuth callback missing authorization code".to_owned(),
            ));
        }
        Ok(code)
    }
}

/// Non-secret OAuth token lifecycle metadata tracked alongside vault entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthTokenMetadata {
    pub server_id: String,
    pub token_type: String,
    pub granted_scopes: Vec<String>,
    pub issued_at_s: u64,
    pub expires_at_s: Option<u64>,
    pub has_refresh_token: bool,
}

impl OAuthTokenMetadata {
    /// Returns `true` if the access token has reached `expires_at_s`.
    #[must_use]
    pub fn is_expired(&self, now_s: u64) -> bool {
        self.expires_at_s.is_some_and(|exp| now_s >= exp)
    }

    /// Returns `true` when the token should be refreshed proactively within `skew_s`.
    #[must_use]
    pub fn needs_refresh(&self, now_s: u64, skew_s: u64) -> bool {
        match self.expires_at_s {
            Some(exp) => now_s.saturating_add(skew_s) >= exp,
            None => false,
        }
    }
}

/// Lifecycle phase of a single MCP OAuth 2.1 authorization handshake.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OAuthFlowPhase {
    #[default]
    Initialized,
    AwaitingCallback { expires_at_s: u64 },
    ExchangingCode,
    Authorized,
    Failed { reason: String },
}

fn is_secure_oauth_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("https://")
        || trimmed.starts_with("http://127.0.0.1")
        || trimmed.starts_with("http://localhost")
        || trimmed.starts_with("http://[::1]")
}

fn is_loopback_redirect(uri: &str) -> bool {
    let trimmed = uri.trim();
    trimmed.starts_with("http://127.0.0.1")
        || trimmed.starts_with("http://localhost")
        || trimmed.starts_with("http://[::1]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_https_and_loopback_redirect_requirements() -> Result<()> {
        let cfg = OAuthClientConfig {
            server_id: "github".to_owned(),
            client_id: "antigravity-desktop".to_owned(),
            authorization_endpoint: "https://github.com/login/oauth/authorize".to_owned(),
            token_endpoint: "https://github.com/login/oauth/access_token".to_owned(),
            redirect_uri: "http://127.0.0.1:43192/callback".to_owned(),
            scopes: vec!["repo".to_owned()],
            challenge_method: PkceChallengeMethod::S256,
        };
        cfg.validate()?;

        let insecure = OAuthClientConfig {
            authorization_endpoint: "http://example.com/auth".to_owned(),
            ..cfg
        };
        assert!(insecure.validate().is_err());
        Ok(())
    }

    #[test]
    fn validates_callback_payload_and_token_refresh_skew() -> Result<()> {
        let ok_cb = OAuthCallbackPayload {
            code: Some("auth_code_123".to_owned()),
            state: "csrf-xyz".to_owned(),
            error: None,
            error_description: None,
        };
        assert_eq!(ok_cb.validate_code()?, "auth_code_123");

        let denied_cb = OAuthCallbackPayload {
            code: None,
            state: "csrf-xyz".to_owned(),
            error: Some("access_denied".to_owned()),
            error_description: Some("user cancelled".to_owned()),
        };
        assert!(denied_cb.validate_code().is_err());

        let meta = OAuthTokenMetadata {
            server_id: "github".to_owned(),
            token_type: "Bearer".to_owned(),
            granted_scopes: vec!["repo".to_owned()],
            issued_at_s: 1_000,
            expires_at_s: Some(4_600),
            has_refresh_token: true,
        };
        assert!(!meta.is_expired(4_500));
        assert!(meta.needs_refresh(4_500, 120));
        Ok(())
    }
}
