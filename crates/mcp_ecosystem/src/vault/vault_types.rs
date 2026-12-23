//! Module `mcp_ecosystem::vault::vault_types`.
//!
//! Domain responsibility: credential format classifications, TTL/rotation
//! policies, ephemeral secret leases, storage backend descriptors, and
//! secret-free vault audit events.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Wire or environment representation of a stored MCP secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretFormat {
    #[default]
    BearerToken,
    ApiKey,
    OAuth2RefreshToken,
    BasicPair,
    CustomHeader,
    EnvironmentMap,
}

/// Key rotation schedule enforced for long-lived MCP credentials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RotationPolicy {
    #[default]
    Manual,
    IntervalSeconds(u64),
    RotateOnScopeChange,
}

/// Storage backend backing [`super::vault_engine::VaultEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultBackendKind {
    #[default]
    InMemoryEphemeral,
    OsKeychain,
    EncryptedFile { path: String },
}

/// Governance policy governing credential issuance, TTL, and environment exposure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialPolicy {
    pub max_ttl_s: Option<u64>,
    pub rotation: RotationPolicy,
    pub require_tool_scope: bool,
    pub allow_env_export: bool,
}

impl Default for CredentialPolicy {
    fn default() -> Self {
        Self {
            max_ttl_s: Some(86_400),
            rotation: RotationPolicy::IntervalSeconds(2_592_000),
            require_tool_scope: true,
            allow_env_export: false,
        }
    }
}

impl CredentialPolicy {
    /// Validates non-zero TTL and rotation intervals.
    pub fn validate(&self) -> Result<()> {
        if self.max_ttl_s == Some(0) {
            return Err(McpEcosystemError::InvalidState(
                "credential max_ttl_s cannot be zero".to_owned(),
            ));
        }
        if let RotationPolicy::IntervalSeconds(secs) = self.rotation {
            if secs == 0 {
                return Err(McpEcosystemError::InvalidState(
                    "rotation interval seconds must be greater than zero".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Returns `true` if a credential created at `created_at_s` is due for rotation.
    #[must_use]
    pub fn needs_rotation(&self, created_at_s: u64, now_s: u64) -> bool {
        match self.rotation {
            RotationPolicy::IntervalSeconds(interval) => {
                now_s.saturating_sub(created_at_s) >= interval
            }
            RotationPolicy::Manual | RotationPolicy::RotateOnScopeChange => false,
        }
    }
}

/// Short-lived authorization lease issued to an MCP tool execution call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretLease {
    pub lease_id: String,
    pub key_id: String,
    pub server_id: String,
    pub format: SecretFormat,
    pub issued_at_s: u64,
    pub expires_at_s: u64,
    pub max_uses: Option<u32>,
    pub uses_remaining: Option<u32>,
    pub revoked: bool,
}

impl SecretLease {
    /// Consumes a single lease authorization use after verifying expiry and revocation.
    pub fn consume_use(&mut self, now_s: u64) -> Result<()> {
        if self.revoked {
            return Err(McpEcosystemError::InvalidState(format!(
                "secret lease '{}' has been revoked",
                self.lease_id
            )));
        }
        if now_s >= self.expires_at_s {
            return Err(McpEcosystemError::InvalidState(format!(
                "secret lease '{}' expired at {}",
                self.lease_id, self.expires_at_s
            )));
        }
        if let Some(remaining) = self.uses_remaining.as_mut() {
            if *remaining == 0 {
                return Err(McpEcosystemError::InvalidState(format!(
                    "secret lease '{}' exhausted remaining uses",
                    self.lease_id
                )));
            }
            *remaining -= 1;
        }
        Ok(())
    }
}

/// Security-auditable vault lifecycle action (never carries raw secret material).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultAuditAction {
    Stored,
    Retrieved,
    LeaseIssued,
    LeaseRevoked,
    ExpiredPurged,
    RotationRequired,
    AccessDenied,
}

/// Redacted audit log entry emitted on credential vault operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultAuditEvent {
    pub timestamp_s: u64,
    pub key_id: String,
    pub server_id: String,
    pub action: VaultAuditAction,
    pub actor_tool: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_policy_and_rotation_schedule() -> Result<()> {
        let policy = CredentialPolicy::default();
        policy.validate()?;
        assert!(!policy.needs_rotation(1_000, 2_000));
        assert!(policy.needs_rotation(1_000, 1_000 + 2_592_000));

        let bad_ttl = CredentialPolicy {
            max_ttl_s: Some(0),
            ..CredentialPolicy::default()
        };
        assert!(bad_ttl.validate().is_err());
        Ok(())
    }

    #[test]
    fn secret_lease_enforces_uses_expiry_and_revocation() -> Result<()> {
        let mut lease = SecretLease {
            lease_id: "lease-1".to_owned(),
            key_id: "github_pat".to_owned(),
            server_id: "github".to_owned(),
            format: SecretFormat::BearerToken,
            issued_at_s: 100,
            expires_at_s: 200,
            max_uses: Some(2),
            uses_remaining: Some(2),
            revoked: false,
        };
        lease.consume_use(150)?;
        lease.consume_use(160)?;
        assert!(lease.consume_use(170).is_err());

        let mut expiring = SecretLease {
            uses_remaining: None,
            ..lease
        };
        assert!(expiring.consume_use(200).is_err());
        Ok(())
    }
}
