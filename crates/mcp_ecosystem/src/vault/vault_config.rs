//! Module `mcp_ecosystem::vault::vault_config`.
//!
//! Domain responsibility: credential vault backend configuration, lease quotas,
//! encryption key derivation parameters, and secret zeroization guarantees.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

use super::vault_types::{CredentialPolicy, VaultBackendKind};

/// Key-derivation and envelope-encryption parameters for persisted vault files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultCryptoConfig {
    pub argon2_memory_kib: u32,
    pub argon2_iterations: u32,
    pub argon2_parallelism: u32,
    pub rekey_interval_days: u32,
}

impl Default for VaultCryptoConfig {
    fn default() -> Self {
        Self {
            argon2_memory_kib: 65_536,
            argon2_iterations: 3,
            argon2_parallelism: 4,
            rekey_interval_days: 90,
        }
    }
}

impl VaultCryptoConfig {
    /// Enforces safe minimum Argon2id cost parameters for local secret stores.
    pub fn validate(self) -> Result<()> {
        if self.argon2_memory_kib < 16_384 || self.argon2_iterations == 0 || self.argon2_parallelism == 0 {
            return Err(McpEcosystemError::InvalidState(
                "vault Argon2id parameters below safe minimum floor".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Complete configuration initializing the MCP credential vault subsystem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultConfig {
    pub backend: VaultBackendKind,
    pub default_policy: CredentialPolicy,
    pub crypto: VaultCryptoConfig,
    pub max_active_leases_per_server: usize,
    pub audit_ring_capacity: usize,
    pub lock_on_idle_seconds: u64,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            backend: VaultBackendKind::OsKeychain,
            default_policy: CredentialPolicy::default(),
            crypto: VaultCryptoConfig::default(),
            max_active_leases_per_server: 16,
            audit_ring_capacity: 512,
            lock_on_idle_seconds: 900,
        }
    }
}

impl VaultConfig {
    /// Ephemeral RAM-only configuration tailored for isolated CI/test runs.
    #[must_use]
    pub fn ephemeral_test() -> Self {
        Self {
            backend: VaultBackendKind::InMemoryEphemeral,
            ..Self::default()
        }
    }

    /// Validates storage backend path, credential policy, crypto params, and lease limits.
    pub fn validate(&self) -> Result<()> {
        self.default_policy.validate()?;
        self.crypto.validate()?;
        if self.max_active_leases_per_server == 0 || self.audit_ring_capacity == 0 {
            return Err(McpEcosystemError::InvalidState(
                "vault max_active_leases_per_server and audit_ring_capacity must be > 0"
                    .to_owned(),
            ));
        }
        if let VaultBackendKind::EncryptedFile { path } = &self.backend {
            if path.trim().is_empty() {
                return Err(McpEcosystemError::InvalidState(
                    "encrypted vault backend requires a non-empty file path".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_vault_config_and_encrypted_file_paths() -> Result<()> {
        VaultConfig::default().validate()?;
        VaultConfig::ephemeral_test().validate()?;

        let blank_file = VaultConfig {
            backend: VaultBackendKind::EncryptedFile {
                path: "   ".to_owned(),
            },
            ..VaultConfig::default()
        };
        assert!(blank_file.validate().is_err());

        let weak_kdf = VaultConfig {
            crypto: VaultCryptoConfig {
                argon2_memory_kib: 1024,
                ..VaultCryptoConfig::default()
            },
            ..VaultConfig::default()
        };
        assert!(weak_kdf.validate().is_err());
        Ok(())
    }
}
